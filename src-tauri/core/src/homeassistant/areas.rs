//! Areas in Home Assistant over its WebSocket API (`achaja ha areas dump | apply plan.json`):
//! listing rooms and entities without one, and assigning devices or entities to areas — Assist
//! then understands "turn off the lights in the bedroom" much better.

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite::Message;

use crate::config;
use crate::error::{AppError, Result};
use crate::json::{read_text, write_json};
use crate::paths::Paths;

type Ws = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

struct Conn {
    ws: Ws,
    /// The id of the last request (HA answers with the same id).
    last_id: u64,
}

fn err(e: impl std::fmt::Display) -> AppError {
    AppError::Http(format!("Home Assistant: {e}"))
}

async fn recv(ws: &mut Ws) -> Result<Value> {
    while let Some(message) = ws.next().await {
        if let Message::Text(text) = message.map_err(err)? {
            return Ok(serde_json::from_str(&text)?);
        }
    }
    Err(err("connection closed"))
}

impl Conn {
    async fn open(paths: &Paths) -> Result<Conn> {
        crate::runtime::install_tls();
        let url = config::load_or_default(paths).str_or("home_assistant.url", "");
        if url.is_empty() {
            return Err(AppError::msg("Brak home_assistant.url w config.json"));
        }
        let ws_url = format!(
            "{}/api/websocket",
            url.replace("https://", "wss://")
                .replace("http://", "ws://")
                .trim_end_matches('/')
        );
        let (mut ws, _) = tokio_tungstenite::connect_async(ws_url.as_str()).await.map_err(err)?;
        recv(&mut ws).await?; // auth_required
        let token = read_text(&paths.ha_token()).unwrap_or_default();
        ws.send(Message::Text(
            json!({"type": "auth", "access_token": token.trim()}).to_string().into(),
        ))
        .await
        .map_err(err)?;
        if recv(&mut ws).await?["type"] != "auth_ok" {
            return Err(AppError::msg("Autoryzacja HA nieudana"));
        }
        Ok(Conn { ws, last_id: 0 })
    }

    async fn call(&mut self, kind: &str, extra: Value) -> Result<Value> {
        self.last_id += 1;
        let mut message = json!({"id": self.last_id, "type": kind});
        if let (Some(fields), Some(more)) = (message.as_object_mut(), extra.as_object()) {
            fields.extend(more.clone());
        }
        self.ws
            .send(Message::Text(message.to_string().into()))
            .await
            .map_err(err)?;
        loop {
            let reply = recv(&mut self.ws).await?;
            if reply["id"] == json!(self.last_id) {
                if reply["success"] == json!(false) {
                    return Err(AppError::msg(format!("{kind}: {}", reply["error"])));
                }
                return Ok(reply["result"].clone());
            }
        }
    }
}

fn list(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

/// The registries read at once, so each entity's row is built without more calls.
struct Registry {
    areas: Vec<Value>,
    devices: Vec<Value>,
    states: Vec<Value>,
}

impl Registry {
    fn area_name(&self, id: &Value) -> Value {
        self.areas
            .iter()
            .find(|x| x["area_id"] == *id)
            .map(|x| x["name"].clone())
            .unwrap_or(Value::Null)
    }

    /// One entity's row: its name, its device and its area (its own, or its device's).
    fn row(&self, entity: &Value) -> Value {
        let device = self
            .devices
            .iter()
            .find(|x| x["id"] == entity["device_id"])
            .cloned()
            .unwrap_or(Value::Null);
        let state = self
            .states
            .iter()
            .find(|x| x["entity_id"] == entity["entity_id"])
            .cloned()
            .unwrap_or(Value::Null);
        let name = [
            &state["attributes"]["friendly_name"],
            &entity["name"],
            &entity["original_name"],
        ]
        .into_iter()
        .find(|x| !x.is_null())
        .cloned()
        .unwrap_or(Value::Null);
        let device_name = if device.is_null() {
            Value::Null
        } else if !device["name_by_user"].is_null() {
            device["name_by_user"].clone()
        } else {
            device["name"].clone()
        };
        let (area, area_from) = if !entity["area_id"].is_null() {
            (entity["area_id"].clone(), json!("entity"))
        } else if !device["area_id"].is_null() {
            (device["area_id"].clone(), json!("device"))
        } else {
            (device["area_id"].clone(), Value::Null)
        };
        json!({"entity_id": entity["entity_id"], "name": name, "device_id": entity["device_id"],
            "device": device_name, "area": self.area_name(&area), "area_from": area_from})
    }
}

/// Entities the user does not see in HA (disabled, hidden, diagnostic) are left out.
fn shown(entity: &Value) -> bool {
    entity["disabled_by"].is_null() && entity["hidden_by"].is_null() && entity["entity_category"].is_null()
}

pub async fn dump(paths: &Paths) -> Result<(usize, usize)> {
    let mut connection = Conn::open(paths).await?;
    let areas = connection.call("config/area_registry/list", json!({})).await?;
    let devices = connection.call("config/device_registry/list", json!({})).await?;
    let entities = connection.call("config/entity_registry/list", json!({})).await?;
    let states = connection.call("get_states", json!({})).await?;
    let registry = Registry {
        areas: list(&areas),
        devices: list(&devices),
        states: list(&states),
    };
    let rows: Vec<Value> = list(&entities)
        .iter()
        .filter(|x| shown(x))
        .map(|entity| registry.row(entity))
        .collect();
    let out_areas: Vec<Value> = registry
        .areas
        .iter()
        .map(|x| json!({"area_id": x["area_id"], "name": x["name"]}))
        .collect();
    let counts = (out_areas.len(), rows.len());
    write_json(
        &paths.state_file("ha_registry.json"),
        &json!({"areas": out_areas, "entities": rows}),
    )?;
    Ok(counts)
}

/// plan: [{"kind": "device"|"entity", "id", "area_id", "area_name"?}] — an unknown area is created.
pub async fn apply(paths: &Paths, plan: &[Value]) -> Result<()> {
    let mut connection = Conn::open(paths).await?;
    let mut existing: Vec<String> = list(&connection.call("config/area_registry/list", json!({})).await?)
        .iter()
        .filter_map(|x| x["area_id"].as_str().map(str::to_string))
        .collect();
    for step in plan {
        let mut area = step["area_id"].as_str().unwrap_or("").to_string();
        if !existing.contains(&area) {
            let created = connection
                .call("config/area_registry/create", json!({"name": step["area_name"]}))
                .await?;
            area = created["area_id"].as_str().unwrap_or("").to_string();
            existing.push(area.clone());
            println!("Utworzono obszar {} ({area})", step["area_name"]);
        }
        let id = step["id"].clone();
        if step["kind"] == "device" {
            connection
                .call(
                    "config/device_registry/update",
                    json!({"device_id": id, "area_id": area}),
                )
                .await?;
        } else {
            connection
                .call(
                    "config/entity_registry/update",
                    json!({"entity_id": id, "area_id": area}),
                )
                .await?;
        }
        println!(
            "{} {} -> {area}",
            step["kind"].as_str().unwrap_or(""),
            step.get("label").unwrap_or(&id)
        );
    }
    Ok(())
}
