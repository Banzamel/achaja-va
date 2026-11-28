//! One piece of news as Achaja shows and says it: {source, title, text, voice}, built here from
//! the model's fields with links, addresses and long numbers removed (phone::clean).

use serde_json::{json, Value};

use crate::phone::clean;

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
    Some(json!({"source": "jira", "title": format!("Jira: {head}"), "text": text, "voice": voice}))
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
    Some(
        json!({"source": "slack", "title": format!("Slack: {from}{at}"), "text": format!("{matter}{ask}"), "voice": voice.replace("..", ".")}),
    )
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
    }
}
