//! Two small parts of the settings for work tools: Gmail's tidying (label proposals and how its
//! filters are made, config.json "gmail") and the Most, the hidden forum where Achaja talks to
//! the user's other Achaja installs through a shared folder (config.json "bridge").

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::config::Config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GmailForm {
    /// Propose labels while tidying (made through the Gmail connector).
    pub labels: bool,
    /// Filters: "ask" (after a yes), "auto" (at once) or "off".
    pub filters: String,
}

impl Default for GmailForm {
    fn default() -> Self {
        GmailForm {
            labels: true,
            filters: "ask".into(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct BridgeForm {
    pub enabled: bool,
    /// The shared folder both installs see (a synced or network folder).
    pub folder: String,
    /// This install's name for the others (empty: the user and the computer).
    pub name: String,
}

pub fn load_gmail(config: &Config) -> GmailForm {
    GmailForm {
        labels: config.bool_or("gmail.labels", true),
        filters: crate::gmail::proposals::mode(config),
    }
}

pub fn load_bridge(config: &Config) -> BridgeForm {
    BridgeForm {
        enabled: config.bool_or("bridge.enabled", false),
        folder: config.str_or("bridge.folder", ""),
        name: config.str_or("bridge.name", ""),
    }
}

/// Writes one section's keys and keeps the others in it (gmail.rules, bridge.allow...).
fn set(config: &mut Value, section: &str, pairs: Vec<(&str, Value)>) {
    let mut map = config[section].as_object().cloned().unwrap_or_default();
    for (key, value) in pairs {
        map.insert(key.into(), value);
    }
    config[section] = Value::Object(map);
}

pub fn apply(config: &mut Value, gmail: &GmailForm, bridge: &BridgeForm) {
    let filters = if crate::gmail::proposals::MODES.contains(&gmail.filters.as_str()) {
        gmail.filters.as_str()
    } else {
        "ask"
    };
    set(
        config,
        "gmail",
        vec![("labels", json!(gmail.labels)), ("filters", json!(filters))],
    );
    let bridge_pairs = vec![
        ("enabled", json!(bridge.enabled)),
        ("folder", json!(bridge.folder.trim())),
        ("name", json!(bridge.name.trim())),
    ];
    set(config, "bridge", bridge_pairs);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_other_keys() {
        let mut config = json!({"bridge": {"allow": ["dom"], "poll_seconds": 20}});
        let gmail = GmailForm {
            labels: false,
            filters: "zle".into(),
        };
        let bridge = BridgeForm {
            enabled: true,
            folder: " D:\\Wspolny ".into(),
            name: "praca".into(),
        };
        apply(&mut config, &gmail, &bridge);
        assert_eq!(
            (config["gmail"]["filters"].as_str(), config["gmail"]["labels"].as_bool()),
            (Some("ask"), Some(false))
        );
        assert_eq!(config["bridge"]["poll_seconds"], 20);
        let back = load_bridge(&Config::new(config.clone()));
        assert_eq!((back.folder.as_str(), back.enabled), ("D:\\Wspolny", true));
        assert_eq!(load_gmail(&Config::new(json!({}))), GmailForm::default());
    }
}
