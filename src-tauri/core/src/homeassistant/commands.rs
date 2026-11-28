//! `achaja ha state | climate | call`: what the MCP server lacks (the air conditioner's HVAC
//! mode above all). Exit codes: 0 ok, 1 error, 2 the state after the change differs, 3 needs
//! --confirmed.

use serde_json::{json, Value};

use super::client::{eid, friendly, Ha};
use super::guard::{guarded, unconfirmed_risk, ALLOWED};
use crate::error::{AppError, Result};

pub const MODES: &[&str] = &["heat", "cool", "auto", "heat_cool", "dry", "fan_only", "off"];
const SETTLE_MS: u64 = 2500;
/// How many matches `ha state` lists, and how many a "which one?" error names.
const LISTED_STATES: usize = 40;
const NAMED_MATCHES: usize = 8;
const LISTED_CHANGES: usize = 20;
/// Exit codes: the state after the change differs; the call needs --confirmed.
const EXIT_DIFFERS: i32 = 2;
const EXIT_NEEDS_CONFIRM: i32 = 3;

fn describe(state: &Value, full: bool) -> String {
    let line = format!(
        "{} ({}): {}",
        eid(state),
        friendly(state),
        state["state"].as_str().unwrap_or("")
    );
    if !full {
        return line;
    }
    let skip = [
        "friendly_name",
        "entity_picture",
        "icon",
        "supported_features",
        "supported_color_modes",
    ];
    let attrs: Vec<String> = state["attributes"]
        .as_object()
        .map(|attributes| {
            attributes
                .iter()
                .filter(|(key, _)| !skip.contains(&key.as_str()))
                .map(|(key, value)| format!("  {key}: {value}"))
                .collect()
        })
        .unwrap_or_default();
    if attrs.is_empty() {
        line
    } else {
        format!("{line}\n{}", attrs.join("\n"))
    }
}

pub fn refuse(what: &str) -> i32 {
    println!("WYMAGA POTWIERDZENIA: {what} - zamki, alarmy, bramy i garaze steruje tylko po 'tak' uzytkownika (uruchom ponownie z --confirmed).");
    EXIT_NEEDS_CONFIRM
}

pub async fn state(ha: &mut Ha, target: &str) -> Result<i32> {
    let found = ha.find(target, None).await?;
    if found.is_empty() {
        return Err(AppError::msg(format!(
            "Nie znalazlam '{target}' (ani urzadzenia, ani obszaru)."
        )));
    }
    for state in found.iter().take(LISTED_STATES) {
        println!("{}", describe(state, found.len() == 1));
    }
    if found.len() > LISTED_STATES {
        println!("... i {} wiecej", found.len() - LISTED_STATES);
    }
    Ok(0)
}

/// The one climate device the target names; an error for none or several.
async fn one_climate(ha: &mut Ha, target: &str) -> Result<Value> {
    let found = ha.find(target, Some("climate")).await?;
    match found.len() {
        0 => Err(AppError::msg(format!("Nie znalazlam urzadzenia '{target}' (climate)."))),
        1 => Ok(found[0].clone()),
        _ => {
            let names: Vec<String> = found
                .iter()
                .take(NAMED_MATCHES)
                .map(|x| format!("{} ({})", eid(x), friendly(x)))
                .collect();
            Err(AppError::msg(format!(
                "Kilka urzadzen pasuje do '{target}': {}. Podaj dokladniejsza nazwe albo entity_id.",
                names.join(", ")
            )))
        }
    }
}

/// The asked mode and temperature against what the device supports.
fn check_request(device: &Value, mode: Option<&str>, temp: Option<f64>) -> Result<()> {
    let modes: Vec<String> = device["attributes"]["hvac_modes"]
        .as_array()
        .map(|list| list.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    if let Some(mode) = mode {
        if !modes.iter().any(|x| x == mode) {
            let list = if modes.is_empty() {
                "brak informacji".into()
            } else {
                modes.join(", ")
            };
            return Err(AppError::msg(format!(
                "{} nie obsluguje trybu '{mode}'. Dostepne tryby: {list}.",
                friendly(device)
            )));
        }
    }
    if let Some(temp) = temp {
        let range = (
            device["attributes"]["min_temp"].as_f64(),
            device["attributes"]["max_temp"].as_f64(),
        );
        if let (Some(low), Some(high)) = range {
            if !(low..=high).contains(&temp) {
                return Err(AppError::msg(format!(
                    "Temperatura {temp} poza zakresem urzadzenia ({low}-{high})."
                )));
            }
        }
        if mode == Some("off") {
            return Err(AppError::msg("Nie ustawiam temperatury przy wylaczaniu (--mode off)."));
        }
    }
    if mode.is_none() && temp.is_none() {
        return Err(AppError::msg("Podaj --mode albo --temp."));
    }
    Ok(())
}

/// Reads the state back after the change: 0 when it matches, 2 when it does not.
async fn verify(ha: &Ha, id: &str, mode: Option<&str>, temp: Option<f64>) -> Result<i32> {
    tokio::time::sleep(std::time::Duration::from_millis(SETTLE_MS)).await;
    let now = ha.state(id).await?;
    let attributes = &now["attributes"];
    let state = now["state"].as_str().unwrap_or("");
    println!(
        "{}: tryb {state}, temperatura zadana {}, w pomieszczeniu {}",
        friendly(&now),
        attributes["temperature"],
        attributes["current_temperature"]
    );
    let mut problems = Vec::new();
    if let Some(mode) = mode.filter(|x| *x != state) {
        problems.push(format!("tryb jest '{state}' zamiast '{mode}'"));
    }
    if let (Some(temp), Some(set)) = (temp, attributes["temperature"].as_f64()) {
        if set != temp {
            problems.push(format!("temperatura zadana to {set} zamiast {temp}"));
        }
    }
    if !problems.is_empty() {
        println!("UWAGA: {}.", problems.join("; "));
        return Ok(EXIT_DIFFERS);
    }
    println!("OK: stan zgodny z zadanym.");
    Ok(0)
}

pub async fn climate(ha: &mut Ha, target: &str, mode: Option<&str>, temp: Option<f64>, confirmed: bool) -> Result<i32> {
    let device = one_climate(ha, target).await?;
    let id = eid(&device);
    if guarded(&device) && !confirmed {
        return Ok(refuse(&id));
    }
    check_request(&device, mode, temp)?;
    // the mode switches the device on; the temperature after it (some units reset it on a mode change)
    if let Some(mode) = mode {
        ha.service("climate", "set_hvac_mode", &json!({"entity_id": id, "hvac_mode": mode}))
            .await?;
    } else if device["state"] == "off" {
        ha.service("climate", "turn_on", &json!({"entity_id": id})).await?;
    }
    if let Some(temp) = temp {
        let value = if temp.fract() == 0.0 {
            json!(temp as i64)
        } else {
            json!(temp)
        };
        ha.service(
            "climate",
            "set_temperature",
            &json!({"entity_id": id, "temperature": value}),
        )
        .await?;
    }
    if ha.dry_run {
        println!("[dry-run] potem GET /api/states/{id} po 2.5 s i porownanie z zadanym stanem");
        return Ok(0);
    }
    verify(ha, &id, mode, temp).await
}

pub async fn call(ha: &mut Ha, domain: &str, service: &str, data: &str, confirmed: bool) -> Result<i32> {
    if !ALLOWED.contains(&domain) {
        return Err(AppError::msg(format!(
            "Domena '{domain}' nie jest dozwolona. Dozwolone: {}.",
            ALLOWED.join(", ")
        )));
    }
    let data: Value = serde_json::from_str(if data.trim().is_empty() { "{}" } else { data })
        .map_err(|e| AppError::msg(format!("Niepoprawny JSON: {e}")))?;
    if !data.is_object() {
        return Err(AppError::msg(
            "Dane uslugi musza byc obiektem JSON, np. {\"entity_id\": \"light.salon\"}.",
        ));
    }
    if !confirmed {
        if let Some(why) = unconfirmed_risk(ha, domain, service, &data).await {
            return Ok(refuse(&why));
        }
    }
    let result = ha.service(domain, service, &data).await?;
    if ha.dry_run {
        return Ok(0);
    }
    let changed: Vec<String> = result
        .as_array()
        .map(|list| {
            list.iter()
                .take(LISTED_CHANGES)
                .map(|state| format!("{}: {}", eid(state), state["state"].as_str().unwrap_or("")))
                .collect()
        })
        .unwrap_or_default();
    if changed.is_empty() {
        println!("OK (usluga wykonana).");
    } else {
        println!("OK: {}", changed.join(", "));
    }
    Ok(0)
}
