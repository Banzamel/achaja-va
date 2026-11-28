//! Mail accounts from config.json: the shared settings of the "mail" section, overridden by each
//! account. mail.enabled switches the whole watcher; "enabled" in an account only that account.

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};

use crate::config::Config;
use crate::error::{AppError, Result};

const IMAPS_PORT: u16 = 993;
const IMAP_PORT: u16 = 143;
/// How often an account without IDLE is polled, unless poll_seconds says otherwise.
pub const DEFAULT_POLL_SECS: f64 = 120.0;

pub const CATEGORIES: &[&str] = &["important", "normal", "ad", "spam", "threat"];

fn defaults() -> Value {
    json!({
        "enabled": true, "model": "haiku", "folder": "INBOX", "security": "ssl", "verify_tls": true,
        "announce": ["important", "threat"], "digest_at": [], "quiet_hours": "", "important_hint": "",
        "important_senders": [], "ignored_senders": [], "delete_after_days": 7, "log_days": 14,
        "scan_existing": true, "scan_existing_days": 30, "scan_attachments": true,
        "blocked_extensions": ["exe", "scr", "com", "pif", "bat", "cmd", "vbs", "vbe", "js", "jse", "wsf", "wsh", "hta",
            "msi", "msix", "appx", "lnk", "iso", "img", "vhd", "vhdx", "jar", "ps1", "cpl", "reg", "docm", "xlsm", "pptm", "one"],
        "poll_seconds": 120, "signature": ""
    })
}

/// "pl" for Polish, "en" for anything else (the mail texts exist in these two).
pub fn lang(config: &Config) -> &'static str {
    if config.language() == "pl" {
        "pl"
    } else {
        "en"
    }
}

/// Where each category goes: a folder name, "keep" (stays in the inbox) or "delete".
pub fn default_handling(lang: &str) -> BTreeMap<String, String> {
    let (ad, threat) = if lang == "pl" {
        ("Achaja/Reklamy", "Achaja/Kwarantanna")
    } else {
        ("Achaja/Ads", "Achaja/Quarantine")
    };
    [
        ("important", "keep"),
        ("normal", "keep"),
        ("ad", ad),
        ("spam", "Achaja/Spam"),
        ("threat", threat),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect()
}

#[derive(Debug, Clone)]
pub struct Account {
    pub raw: Map<String, Value>,
    pub name: String,
    pub address: String,
    pub handling: BTreeMap<String, String>,
}

impl Account {
    /// A setting as text (numbers too, so a port typed as a number still reads).
    pub fn text(&self, key: &str) -> String {
        match self.raw.get(key) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            _ => String::new(),
        }
    }
    pub fn number(&self, key: &str, default: f64) -> f64 {
        self.raw
            .get(key)
            .and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
            .unwrap_or(default)
    }
    pub fn flag(&self, key: &str, default: bool) -> bool {
        self.raw.get(key).and_then(Value::as_bool).unwrap_or(default)
    }
    pub fn list(&self, key: &str) -> Vec<String> {
        self.raw
            .get(key)
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
            .unwrap_or_default()
    }
    pub fn host(&self) -> String {
        self.text("host")
    }
    pub fn user(&self) -> String {
        self.text("user")
    }
    pub fn folder(&self) -> String {
        let folder = self.text("folder");
        if folder.is_empty() {
            "INBOX".into()
        } else {
            folder
        }
    }
    pub fn security(&self) -> String {
        let security = self.text("security");
        if security.is_empty() {
            "ssl".into()
        } else {
            security
        }
    }
    pub fn port(&self) -> u16 {
        let port = self.number("port", 0.0) as u16;
        if port > 0 {
            port
        } else if self.security() == "ssl" {
            IMAPS_PORT
        } else {
            IMAP_PORT
        }
    }
    pub fn enabled(&self) -> bool {
        self.flag("enabled", true)
    }
    /// A file-name safe form of the name (the account's state file).
    pub fn safe_name(&self) -> String {
        self.name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect()
    }
}

/// The shared "mail" settings over the defaults; keys starting with '_' are comments.
fn shared_settings(mail: &Value) -> Map<String, Value> {
    let mut base = defaults().as_object().cloned().unwrap_or_default();
    if let Some(section) = mail.as_object() {
        for (key, value) in section {
            if key != "accounts" && key != "enabled" && !key.starts_with('_') {
                base.insert(key.clone(), value.clone());
            }
        }
    }
    base
}

/// Default handling, then the shared overrides, then the account's own.
fn handling_of(base: &Map<String, Value>, raw: &Value, lang: &str) -> BTreeMap<String, String> {
    let mut handling = default_handling(lang);
    for source in [&base.get("handling").cloned().unwrap_or(Value::Null), &raw["handling"]] {
        let Some(overrides) = source.as_object() else { continue };
        for (category, target) in overrides {
            if let Some(target) = target.as_str() {
                handling.insert(category.clone(), target.to_string());
            }
        }
    }
    handling
}

/// One account entry merged over the shared settings; None without a host or a user.
fn account_from(base: &Map<String, Value>, raw: &Value, lang: &str) -> Option<Account> {
    let own = raw.as_object()?;
    let mut merged = base.clone();
    for (key, value) in own {
        if !key.starts_with('_') {
            merged.insert(key.clone(), value.clone());
        }
    }
    let account = Account {
        raw: merged,
        name: String::new(),
        address: String::new(),
        handling: handling_of(base, raw, lang),
    };

    let user = account.user();
    if account.host().is_empty() || user.is_empty() {
        return None;
    }
    let or_user = |key: &str| {
        let value = account.text(key);
        if value.is_empty() {
            user.clone()
        } else {
            value
        }
    };
    let (name, address) = (or_user("name"), or_user("address"));
    Some(Account {
        name,
        address,
        ..account
    })
}

pub fn accounts(config: &Config, include_disabled: bool) -> Vec<Account> {
    let mail = config.section("mail");
    let base = shared_settings(&mail);
    let lang = lang(config);
    mail["accounts"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|raw| account_from(&base, raw, lang))
        .filter(|account| account.enabled() || include_disabled)
        .collect()
}

pub fn find_account(config: &Config, name: &str) -> Result<Account> {
    accounts(config, true)
        .into_iter()
        .find(|a| a.name.eq_ignore_ascii_case(name) || a.address.eq_ignore_ascii_case(name))
        .ok_or_else(|| AppError::msg(format!("Nie ma konta '{name}' w config.json (mail.accounts).")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_shared_settings_and_overrides() {
        let config = Config::new(
            json!({"language": "pl", "mail": {"enabled": true, "delete_after_days": 3, "handling": {"spam": "delete"},
            "accounts": [{"host": "h", "user": "a@b.pl", "delete_after_days": 1}, {"host": "", "user": "x"}, {"host": "h2", "user": "c@d", "enabled": false}]}}),
        );
        let list = accounts(&config, false);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "a@b.pl");
        assert_eq!(list[0].number("delete_after_days", 0.0), 1.0);
        assert_eq!(list[0].handling["spam"], "delete");
        assert_eq!(list[0].handling["ad"], "Achaja/Reklamy");
        assert_eq!(list[0].port(), 993);
        assert_eq!(accounts(&config, true).len(), 2);
    }
}
