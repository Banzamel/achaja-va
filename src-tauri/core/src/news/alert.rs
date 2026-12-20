//! One piece of news as Achaja shows and says it: {source, title, text, voice}, built here from
//! the model's fields with links, addresses and long numbers removed (phone::clean). The message
//! as written goes along as "original" (and a Slack message's permalink as "url", its Jira issue as
//! "issue") for the window's details only: never said or pushed.

use serde_json::{json, Value};

use crate::phone::clean;

/// The original stays readable in the details window without growing state.json past reason.
const ORIGINAL_CHARS: usize = 1500;

/// A suggested answer is a few sentences; a longer one is not an answer to send.
const SUGGESTION_CHARS: usize = 600;

/// The model's urgency, or "normal" for anything it did not mean as one of the three.
fn urgency(item: &Value) -> &'static str {
    match item["urgency"].as_str() {
        Some("high") => "high",
        Some("low") => "low",
        _ => "normal",
    }
}

/// The text as written, without control characters (line breaks stay), at most ORIGINAL_CHARS.
fn original(item: &Value) -> String {
    plain(item["original"].as_str().unwrap_or(""), ORIGINAL_CHARS)
}

/// A text without control characters (line breaks stay), at most `limit` characters.
fn plain(text: &str, limit: usize) -> String {
    let kept: String = text
        .chars()
        .filter(|x| *x == '\n' || !x.is_control())
        .take(limit)
        .collect();
    kept.trim().to_string()
}

pub fn from_jira(item: &Value, lang: &str) -> Option<Value> {
    let key = clean(item["key"].as_str().unwrap_or(""), 20);
    let title = clean(item["title"].as_str().unwrap_or(""), 90);
    let change = crate::text::cap(&clean(item["change"].as_str().unwrap_or(""), 140));
    if key.is_empty() && change.is_empty() {
        return None;
    }
    let due = clean(item["due"].as_str().unwrap_or(""), 40);
    let pl = lang == "pl";
    let mut text = if change.is_empty() {
        title.clone()
    } else {
        change.clone()
    };
    if !due.is_empty() {
        text = format!("{text}. {}: {due}", if pl { "Termin" } else { "Due" });
    }
    let head = if title.is_empty() {
        key.clone()
    } else {
        format!("{key} {title}")
    };
    let voice = format!("Jira. {}. {text}.", if title.is_empty() { &key } else { &title }).replace("..", ".");
    Some(
        json!({"source": "jira", "title": format!("Jira: {head}"), "text": text, "voice": voice, "original": original(item)}),
    )
}

/// A message's permalink when it is an https address on slack.com; anything else is dropped.
pub fn slack_link(link: &str) -> String {
    let link = link.trim();
    let host = link
        .strip_prefix("https://")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("");
    let slack = host == "slack.com" || host.ends_with(".slack.com");
    if slack && !link.contains(char::is_whitespace) {
        link.to_string()
    } else {
        String::new()
    }
}

pub fn from_slack(item: &Value, lang: &str) -> Option<Value> {
    let from = clean(item["from"].as_str().unwrap_or(""), 50);
    let place = clean(item["where"].as_str().unwrap_or(""), 40);
    let matter = crate::text::cap(&clean(item["matter"].as_str().unwrap_or(""), 140));
    if from.is_empty() && matter.is_empty() {
        return None;
    }
    let pl = lang == "pl";
    let dm = place.is_empty() || place.eq_ignore_ascii_case("dm");
    let at = if dm { String::new() } else { format!(" #{place}") };
    let waits = item["reply"] == json!(true);
    let ask = match (waits, pl) {
        (true, true) => " Czeka na odpowiedź.",
        (true, false) => " Waiting for your answer.",
        _ => "",
    };
    let voice = format!("Slack. {from}{at}: {matter}.{ask}");
    Some(json!({
        "source": "slack",
        "id": item["id"].as_str().unwrap_or(""),
        "title": format!("Slack: {from}{at}"),
        "text": format!("{matter}{ask}"),
        "voice": voice.replace("..", "."),
        "original": original(item),
        "url": slack_link(item["link"].as_str().unwrap_or("")),
        "issue": item["issue"].as_str().unwrap_or(""),
        "reply": waits,
        "urgency": urgency(item),
        "suggestion": plain(item["suggestion"].as_str().unwrap_or(""), SUGGESTION_CHARS),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_texts_without_links() {
        let jira = from_jira(&json!({"key": "ABC-12", "title": "Logowanie", "change": "kasia przypisała zadanie do ciebie, zobacz https://x.atlassian.net", "due": "jutro"}), "pl").unwrap();
        assert_eq!(jira["title"], "Jira: ABC-12 Logowanie");
        assert_eq!(
            jira["text"],
            "Kasia przypisała zadanie do ciebie, zobacz. Termin: jutro"
        );
        let slack = from_slack(
            &json!({"from": "Marek", "where": "dev", "matter": "pyta o wdrożenie", "reply": true}),
            "pl",
        )
        .unwrap();
        assert_eq!(slack["title"], "Slack: Marek #dev");
        assert_eq!(
            slack["voice"],
            "Slack. Marek #dev: Pyta o wdrożenie. Czeka na odpowiedź."
        );
        assert!(from_slack(&json!({"from": "", "matter": ""}), "pl").is_none());
        assert_eq!(
            (slack["reply"].as_bool(), slack["urgency"].as_str()),
            (Some(true), Some("normal"))
        );
        let urgent =
            json!({"from": "Ola", "matter": "x", "urgency": "high", "suggestion": "Sprawdzę i dam znać.\u{7}"});
        let urgent = from_slack(&urgent, "pl").unwrap();
        assert_eq!(
            (urgent["urgency"].as_str(), urgent["suggestion"].as_str()),
            (Some("high"), Some("Sprawdzę i dam znać."))
        );
    }

    #[test]
    fn keeps_the_original_for_the_window_only() {
        let item = json!({"from": "Marek", "matter": "pyta o wdrożenie", "original": "Hej,\nkiedy wdrożenie?\u{7}"});
        let slack = from_slack(&item, "pl").unwrap();
        assert_eq!(slack["original"], "Hej,\nkiedy wdrożenie?");
        assert!(!slack["voice"].as_str().unwrap().contains("Hej"));
        assert_eq!(slack["url"], "");
        let linked = json!({"from": "Ola", "matter": "x", "link": "https://firma.slack.com/archives/C1/p1"});
        assert_eq!(
            from_slack(&linked, "pl").unwrap()["url"],
            "https://firma.slack.com/archives/C1/p1"
        );
        let foreign = json!({"from": "Ola", "matter": "x", "link": "https://evil.example/slack.com"});
        assert_eq!(from_slack(&foreign, "pl").unwrap()["url"], "");

        let long = "x".repeat(ORIGINAL_CHARS + 10);
        let jira = from_jira(&json!({"key": "A-1", "change": "komentarz", "original": long}), "pl").unwrap();
        assert_eq!(
            jira["original"].as_str().map(|x| x.chars().count()),
            Some(ORIGINAL_CHARS)
        );
    }
}
