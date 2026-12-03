//! Jira issues where someone mentioned me, for the Today panel's Jira card next to my open
//! issues: taken from the news checks (an item with "mention"), kept two weeks, newest first,
//! one entry per issue. The link to an issue is built from the site url the check learned.

use serde_json::{json, Value};

use crate::json::now;

const KEPT_SECS: f64 = 14.0 * 86_400.0;
const MAX_KEPT: usize = 6;
const KEY_CHARS: usize = 30;

/// Adds the new mentions among `items` (only those worth a notification) to state["jira_mentions"].
pub fn remember(state: &mut Value, items: &[Value]) {
    let at = now();
    let mut kept: Vec<Value> = state["jira_mentions"].as_array().cloned().unwrap_or_default();
    for item in items
        .iter()
        .filter(|item| item["notify"] == json!(true) && item["mention"] == json!(true))
    {
        let key = item["key"].as_str().unwrap_or("");
        if key.is_empty() {
            continue;
        }
        kept.retain(|old| old["key"].as_str() != Some(key));
        kept.insert(
            0,
            json!({"key": key, "title": item["title"], "who": item["who"], "original": item["original"], "at": at}),
        );
    }
    kept.retain(|old| at - old["at"].as_f64().unwrap_or(0.0) < KEPT_SECS);
    kept.truncate(MAX_KEPT);
    state["jira_mentions"] = json!(kept);
}

/// https://<site>/browse/<KEY>, or empty when the site is unknown or the key looks wrong.
pub fn link(site: &str, key: &str) -> String {
    let site = site.trim().trim_end_matches('/');
    let key_ok =
        !key.is_empty() && key.len() <= KEY_CHARS && key.chars().all(|x| x.is_ascii_alphanumeric() || x == '-');
    let site_ok = site.starts_with("https://") && !site["https://".len()..].contains(['/', '?', '#', ' ']);
    if key_ok && site_ok {
        format!("{site}/browse/{key}")
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_one_mention_per_issue_newest_first() {
        let mut state = json!({});
        let mention = |key: &str, who: &str| json!({"key": key, "notify": true, "mention": true, "title": "T", "who": who, "original": "@ty zobacz"});
        remember(
            &mut state,
            &[
                mention("A-1", "Kasia"),
                json!({"key": "A-2", "notify": true, "mention": false}),
            ],
        );
        remember(&mut state, &[mention("A-1", "Marek")]);
        let kept = state["jira_mentions"].as_array().unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0]["who"], "Marek");
    }

    #[test]
    fn links_only_to_a_plain_site_and_key() {
        assert_eq!(
            link("https://firma.atlassian.net/", "ABC-12"),
            "https://firma.atlassian.net/browse/ABC-12"
        );
        assert_eq!(link("", "ABC-12"), "");
        assert_eq!(link("http://firma.atlassian.net", "ABC-12"), "");
        assert_eq!(link("https://firma.atlassian.net", "ABC 12"), "");
    }
}
