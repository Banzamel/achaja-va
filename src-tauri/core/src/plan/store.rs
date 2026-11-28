//! The plan in state\plan.json: reminders spoken aloud (say), commands Achaja sends herself
//! (prompt, marked [ZAPLANOWANE]) and background jobs (job). The listener takes what is due;
//! a missed one-off reminder is said late, a missed repeat waits for the next time.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::schedule::{from_ts, next_time, to_ts};
use crate::json::{now, read_json, write_json};
use crate::paths::Paths;

pub const ALLOW: &[&str] = &["mail", "mcp", "delete", "push", "deploy", "home"];
/// A repeat missed by more than this skips the run instead of starting late.
const LATE_REPEAT: f64 = 3600.0;
/// A one-off reminder later than this says it is late.
const LATE_REMINDER: f64 = 300.0;
/// A one-off command or job this late no longer starts by itself.
const STALE_AFTER: f64 = 6.0 * 3600.0;
const DAY: f64 = 86_400.0;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub id: u64,
    pub kind: String,
    pub text: String,
    pub next: f64,
    #[serde(default)]
    pub repeat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow: Option<Vec<String>>,
    /// Paused (pause.rs): 0 = until resumed, a timestamp = until then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused_until: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Plan {
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default = "one")]
    pub next_id: u64,
}

fn one() -> u64 {
    1
}

#[derive(Debug, Clone, PartialEq)]
pub struct Due {
    pub kind: String,
    pub text: String,
    pub item: Item,
}

pub fn kind_name(kind: &str) -> &str {
    match kind {
        "say" => "przypomnienie",
        "prompt" => "polecenie",
        "job" => "zadanie w tle",
        other => other,
    }
}

pub fn load(paths: &Paths) -> Plan {
    let raw: Value = read_json(&paths.state_file("plan.json"), Value::Null);
    serde_json::from_value(raw).unwrap_or(Plan {
        items: Vec::new(),
        next_id: 1,
    })
}

pub fn save(paths: &Paths, plan: &Plan) {
    let _ = write_json(&paths.state_file("plan.json"), plan);
}

pub fn items(paths: &Paths) -> Vec<Item> {
    let mut list = load(paths).items;
    list.sort_by(|a, b| a.next.total_cmp(&b.next));
    list
}

pub fn find(paths: &Paths, id: &str) -> Option<Item> {
    load(paths).items.into_iter().find(|item| item.id.to_string() == id)
}

/// Removes one item or "all"; how many were removed.
pub fn remove(paths: &Paths, target: &str) -> usize {
    let mut plan = load(paths);
    let before = plan.items.len();
    plan.items
        .retain(|item| target != "all" && item.id.to_string() != target);
    save(paths, &plan);
    before - plan.items.len()
}
/// What a one-off that came due says: a stale command or job is only mentioned, a late reminder
/// says it is late, anything else goes as planned.
fn one_off(item: &Item, stale: bool, late: f64) -> (String, String) {
    let when = from_ts(item.next);
    if stale {
        // an old command or job does not start by itself any more; it is only mentioned
        let what = item.name.clone().unwrap_or_else(|| item.text.clone());
        let text = format!(
            "Przegapiłam zaplanowane {} z {}: {what}",
            kind_name(&item.kind),
            when.format("%d.%m %H:%M")
        );
        return ("say".to_string(), text);
    }
    if item.kind == "say" && late > LATE_REMINDER {
        let text = format!("Spóźnione przypomnienie z {}: {}", when.format("%H:%M"), item.text);
        return ("say".to_string(), text);
    }
    (item.kind.clone(), item.text.clone())
}

/// The next run of a repeat after `at` (a day later when the rule gives none).
fn next_run(rule: &str, at: f64) -> f64 {
    next_time(rule, from_ts(at)).map(to_ts).unwrap_or(at + DAY)
}

/// What is due now among the given kinds; moves repeats on and drops one-offs.
pub fn take_due(paths: &Paths, kinds: &[&str], at: Option<f64>) -> Vec<Due> {
    let at = at.unwrap_or_else(now);
    let mut plan = load(paths);
    let (mut due, mut keep, mut changed) = (Vec::new(), Vec::new(), false);
    for mut item in std::mem::take(&mut plan.items) {
        let runs_itself = item.kind == "prompt" || item.kind == "job";
        let stale = runs_itself && item.repeat.is_none() && at - item.next > STALE_AFTER;
        let wanted = kinds.contains(&item.kind.as_str()) || (stale && kinds.contains(&"say"));
        if item.next > at || !wanted {
            keep.push(item);
            continue;
        }
        changed = true;
        if item.paused_until.is_some_and(|until| until > 0.0 && until <= at) {
            item.paused_until = None; // the pause is over
        }
        if super::pause::paused_at(&item, at) {
            // paused: a repeat skips this run, a one-off waits for the resume
            if let Some(rule) = item.repeat.clone() {
                item.next = next_run(&rule, at);
            }
            keep.push(item);
            continue;
        }
        let late = at - item.next;
        let Some(rule) = item.repeat.clone() else {
            let (kind, text) = one_off(&item, stale, late);
            due.push(Due { kind, text, item });
            continue;
        };
        if late <= LATE_REPEAT {
            due.push(Due {
                kind: item.kind.clone(),
                text: item.text.clone(),
                item: item.clone(),
            });
        }
        item.next = next_run(&rule, at);
        keep.push(item);
    }
    plan.items = keep;
    if changed {
        save(paths, &plan);
    }
    due
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: u64, kind: &str, next: f64, repeat: Option<&str>) -> Item {
        Item {
            id,
            kind: kind.into(),
            text: format!("t{id}"),
            next,
            repeat: repeat.map(str::to_string),
            name: None,
            rules: None,
            allow: None,
            paused_until: None,
        }
    }

    #[test]
    fn takes_due_items_by_kind() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let at = 1_800_000_000.0;
        save(
            &paths,
            &Plan {
                items: vec![
                    item(1, "say", at - 10.0, None),
                    item(2, "prompt", at - 10.0, None),
                    item(3, "job", at - 10.0, Some("daily 08:00")),
                    item(4, "say", at + 100.0, None),
                ],
                next_id: 5,
            },
        );
        let due = take_due(&paths, &["say", "job"], Some(at));
        assert_eq!(due.iter().map(|due| due.item.id).collect::<Vec<_>>(), [1, 3]);
        let left: Vec<u64> = load(&paths).items.iter().map(|item| item.id).collect();
        assert_eq!(left, [2, 3, 4]);
        assert!(load(&paths).items.iter().find(|item| item.id == 3).unwrap().next > at);
    }

    #[test]
    fn stale_commands_are_only_mentioned() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let at = 1_800_000_000.0;
        save(
            &paths,
            &Plan {
                items: vec![item(1, "prompt", at - 8.0 * 3600.0, None)],
                next_id: 2,
            },
        );
        let due = take_due(&paths, &["say"], Some(at));
        assert_eq!(due[0].kind, "say");
        assert!(due[0].text.starts_with("Przegapiłam zaplanowane polecenie"));
    }
}
