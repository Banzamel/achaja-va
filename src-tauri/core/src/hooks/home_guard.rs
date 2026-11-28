//! PreToolUse hook for the home-assistant MCP server: one command for the area "garage" or the
//! domain "cover" could open a gate, so the target is expanded to entities (over the REST API)
//! and refused when it reaches a lock, alarm, gate or garage, or when it cannot be checked.
//! After the user's yes, Achaja does it with `achaja ha ... --confirmed` (MCP has no such flag).

use serde_json::Value;

use super::gate::deny;
use crate::homeassistant::client::{eid, friendly, Ha};
use crate::homeassistant::guard::{as_list, guarded, GUARDED, GUARDED_CLASSES, GUARDED_WORDS};
use crate::paths::Paths;
use crate::text::fold;

const READ_ONLY: &[&str] = &["Get", "get_", "list_"];
const RISKY_PREFIXES: &[&str] = &["HassTurnOn", "HassTurnOff", "HassToggle", "HassSetPosition"];
const RISKY_WORDS: &[&str] = &[
    "lock", "alarm", "cover", "valve", "open", "close", "gate", "garage", "door",
];

pub fn deny_home(reason: &str) -> Value {
    deny(format!(
        "WYMAGA POTWIERDZENIA: {reason}. Zamki, alarmy, bramy i garaze steruje sie tylko po 'tak' uzytkownika: zapytaj glosowo, a po 'tak' wykonaj to przez achaja.cmd ha z --confirmed (np. achaja.cmd ha call cover open_cover '{{\"entity_id\": \"cover.brama\"}}' --confirmed). Jesli to zwykle urzadzenie (nie zamek, brama ani alarm), wskaz je dokladna nazwa albo uzyj achaja.cmd ha call z dokladnym entity_id - wtedy bez pytania."
    ))
}

/// The pool so far narrowed to `ids` (every area and floor named must hold the entity).
fn narrow(pool: Option<Vec<String>>, ids: Vec<String>) -> Option<Vec<String>> {
    Some(match pool {
        None => ids,
        Some(pool) => pool.into_iter().filter(|id| ids.contains(id)).collect(),
    })
}

/// The entity ids of the areas and floors named in the call; Err when one is unknown.
async fn area_pool(ha: &mut Ha, args: &Value) -> Result<Option<Vec<String>>, ()> {
    let mut pool: Option<Vec<String>> = None;
    for area in as_list(&args["area"]) {
        let ids = ha.area_entities(&area).await.map_err(|_| ())?;
        if ids.is_empty() {
            return Err(()); // an area we do not know: no guessing
        }
        pool = narrow(pool, ids);
    }
    for floor in as_list(&args["floor"]) {
        let quoted = serde_json::to_string(&floor).map_err(|_| ())?;
        let template = format!("{{{{ ((floor_areas({quoted}) | map('area_entities') | sum(start=[])) + (floor_areas({quoted}) | map('area_devices') | sum(start=[]) | map('device_entities') | sum(start=[]))) | unique | list | tojson }}}}");
        let ids = ha.template_ids(&template).await.map_err(|_| ())?;
        if ids.is_empty() {
            return Err(());
        }
        pool = narrow(pool, ids);
    }
    Ok(pool)
}

/// The entities the call may reach; None = cannot tell.
async fn entities_for(ha: &mut Ha, args: &Value) -> Option<Vec<Value>> {
    let domains: Vec<String> = as_list(&args["domain"])
        .iter()
        .map(|domain| domain.to_lowercase())
        .collect();
    let states = ha.states().await.ok()?;
    let pool = area_pool(ha, args).await.ok()?;
    let in_domain = |id: &str| {
        domains.is_empty()
            || domains
                .iter()
                .any(|domain| id.split('.').next() == Some(domain.as_str()))
    };
    let in_pool = |id: &str| pool.as_ref().map_or(true, |pool| pool.iter().any(|known| known == id));
    let mut candidates: Vec<Value> = states
        .into_iter()
        .filter(|state| in_domain(&eid(state)) && in_pool(&eid(state)))
        .collect();
    let names = as_list(&args["name"]);
    if !names.is_empty() {
        let wanted: Vec<String> = names.iter().map(|name| fold(name)).collect();
        candidates.retain(|state| {
            let (label, id) = (fold(&friendly(state)), fold(&eid(state)));
            wanted.iter().any(|name| label.contains(name) || id.contains(name))
        });
        if candidates.is_empty() {
            return None; // a name outside the entity list (an alias): unknown what HA picks
        }
    }
    Some(candidates)
}

async fn check(paths: &Paths, tool: &str, args: &Value) -> Option<String> {
    let text = fold(
        &[as_list(&args["name"]), as_list(&args["area"]), as_list(&args["floor"])]
            .concat()
            .join(" "),
    );
    if GUARDED_WORDS.iter().any(|word| text.contains(word)) {
        return Some(format!("{tool} dla '{text}'"));
    }
    let domains = as_list(&args["domain"]);
    if domains
        .iter()
        .any(|domain| GUARDED.contains(&domain.to_lowercase().as_str()))
    {
        return Some(format!("{tool} dla domeny {}", domains.join(", ")));
    }
    let classes = as_list(&args["device_class"]);
    if classes
        .iter()
        .any(|class| GUARDED_CLASSES.contains(&class.to_lowercase().as_str()))
    {
        return Some(format!("{tool} dla urzadzen typu {}", classes.join(", ")));
    }
    let found = match Ha::new(paths, false) {
        Ok(mut ha) => entities_for(&mut ha, args).await,
        Err(_) => None,
    };
    let Some(found) = found else {
        return Some(format!(
            "{tool}: nie udalo sie sprawdzic, ktore urzadzenia obejmie to polecenie"
        ));
    };
    found
        .iter()
        .find(|state| guarded(state))
        .map(|state| format!("{tool} obejmuje {} ({})", eid(state), friendly(state)))
}

pub fn decide(paths: &Paths, data: &Value) -> Option<Value> {
    let tool = data["tool_name"]
        .as_str()
        .unwrap_or("")
        .rsplit("__")
        .next()
        .unwrap_or("")
        .to_string();
    let args = if data["tool_input"].is_object() {
        data["tool_input"].clone()
    } else {
        return None;
    };
    if tool.is_empty() || READ_ONLY.iter().any(|prefix| tool.starts_with(prefix)) {
        return None;
    }
    if GUARDED_WORDS.iter().any(|word| fold(&tool).contains(word)) {
        return Some(deny_home(&format!("skrypt {tool}"))); // an HA script exposed as a tool
    }
    let risky = RISKY_PREFIXES.iter().any(|prefix| tool.starts_with(prefix))
        || RISKY_WORDS.iter().any(|word| tool.to_lowercase().contains(word));
    if !risky {
        return None;
    }
    let reason = crate::runtime::block_on(async { Ok(check(paths, &tool, &args).await) })
        .unwrap_or_else(|e| Some(format!("blad sprawdzania ({e})")));
    reason.map(|reason| deny_home(&reason))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn refuses_gate_words_without_asking_ha() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let out = decide(
            &paths,
            &json!({"tool_name": "mcp__home-assistant__HassTurnOn", "tool_input": {"name": "Brama"}}),
        );
        assert!(out.is_some());
        assert!(decide(
            &paths,
            &json!({"tool_name": "mcp__home-assistant__GetLiveContext", "tool_input": {}})
        )
        .is_none());
        assert!(decide(
            &paths,
            &json!({"tool_name": "mcp__home-assistant__HassLightSet", "tool_input": {"name": "x"}})
        )
        .is_none());
        // no address or token: cannot check, so it is refused
        assert!(decide(
            &paths,
            &json!({"tool_name": "mcp__home-assistant__HassTurnOff", "tool_input": {"area": "salon"}})
        )
        .is_some());
    }
}
