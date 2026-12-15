//! What a reading changes in an issue's dossier: new comments and messages join the known ones, the
//! list of files is replaced, the summary is the new one. Links lead only to the user's own Jira
//! site and to Slack.

use serde_json::{json, Value};

use super::queue::moment;
use crate::knowledge::issue::model::{Comment, Dossier, File, Message};
use crate::knowledge::issue::store::add_messages;
use crate::news::alert::slack_link;
use crate::news::board::{Board, Issue};
use crate::text::truncate_chars;

const DESCRIPTION_CHARS: usize = 3000;
const COMMENT_CHARS: usize = 1500;
const MESSAGE_CHARS: usize = 1500;
const SUMMARY_CHARS: usize = 1200;
const LINE_CHARS: usize = 300;
const DECISIONS_MAX: usize = 8;
const COMMENTS_MAX: usize = 60;
const FILES_MAX: usize = 40;

/// A text of the model without control characters (line breaks stay).
fn text(value: &Value, limit: usize) -> String {
    let kept: String = value
        .as_str()
        .unwrap_or("")
        .chars()
        .filter(|x| *x == '\n' || !x.is_control())
        .collect();
    truncate_chars(kept.trim(), limit)
}

fn line(value: &Value) -> String {
    crate::text::squash(&text(value, LINE_CHARS))
}

fn rows(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn comment(item: &Value) -> Comment {
    Comment {
        id: line(&item["id"]),
        author: line(&item["author"]),
        at: line(&item["at"]),
        text: text(&item["text"], COMMENT_CHARS),
    }
}

fn file(item: &Value, site: &str) -> File {
    let url = line(&item["url"]);
    let own = site.starts_with("https://") && url.starts_with(&format!("{site}/")) && !url.contains(' ');
    File {
        name: line(&item["name"]),
        kind: line(&item["kind"]),
        author: line(&item["author"]),
        at: line(&item["at"]),
        url: if own { url } else { String::new() },
    }
}

/// When a message was written: the ts after the channel in its id.
pub fn message_time(id: &str) -> f64 {
    id.rsplit(':').next().and_then(|ts| ts.parse().ok()).unwrap_or(0.0)
}

fn message(item: &Value) -> Message {
    let id = line(&item["id"]);
    Message {
        at: message_time(&id),
        id,
        place: line(&item["place"]),
        from: line(&item["from"]),
        text: text(&item["text"], MESSAGE_CHARS),
        link: slack_link(item["link"].as_str().unwrap_or("")),
        guessed: item["guessed"] == json!(true),
    }
}

fn add_comments(dossier: &mut Dossier, found: Vec<Comment>) {
    for comment in found.into_iter().filter(|comment| !comment.id.is_empty()) {
        match dossier.comments.iter_mut().find(|old| old.id == comment.id) {
            Some(old) => *old = comment, // edited
            None => dossier.comments.push(comment),
        }
    }
    dossier.comments.sort_by(|a, b| a.at.cmp(&b.at));
    let extra = dossier.comments.len().saturating_sub(COMMENTS_MAX);
    dossier.comments.drain(..extra);
}

/// The facts the board already knows about the issue.
pub fn board_facts(dossier: &mut Dossier, board: &Board, issue: &Issue) {
    dossier.key = issue.key.clone();
    dossier.url = crate::news::mentions::link(&board.site, &issue.key);
    dossier.title = issue.title.clone();
    dossier.status = issue.status.clone();
    dossier.assignee = issue.assignee.clone();
    dossier.reporter = issue.reporter.clone();
    dossier.priority = issue.priority.clone();
    dossier.due = issue.due.clone();
    dossier.pages = issue.pages.clone();
}

fn take_texts(dossier: &mut Dossier, found: &Value) {
    dossier.description = text(&found["description"], DESCRIPTION_CHARS);
    dossier.summary = text(&found["summary"], SUMMARY_CHARS);
    dossier.waiting = line(&found["waiting"]);
    dossier.next = line(&found["next"]);
    dossier.decisions = rows(&found["decisions"])
        .take(DECISIONS_MAX)
        .map(line)
        .filter(|decision| !decision.is_empty())
        .collect();
}

/// Adds the messages found and returns the new ones written by others.
fn take_messages(dossier: &mut Dossier, found: &Value) -> Vec<Message> {
    let mine: Vec<String> = rows(found)
        .filter(|item| item["mine"] == json!(true))
        .map(|item| line(&item["id"]))
        .collect();
    let mut added = add_messages(dossier, rows(found).map(message).collect());
    added.retain(|message| !mine.contains(&message.id));
    added
}

/// Takes the reading started at `started` in; returns the Slack messages by others it found new.
pub fn apply(dossier: &mut Dossier, site: &str, found: &Value, slack: bool, started: f64) -> Vec<Message> {
    // a message or a note that came while the reading ran is not in its summary
    let newer = dossier.notes.iter().any(|note| note.at > started)
        || dossier.messages.iter().any(|message| message.at > started);
    take_texts(dossier, found);
    add_comments(dossier, rows(&found["comments"]).map(comment).collect());
    dossier.files = rows(&found["files"])
        .take(FILES_MAX)
        .map(|item| file(item, site))
        .filter(|file| !file.name.is_empty())
        .collect();
    dossier.stale = newer;
    dossier.read_at = started;
    if !slack {
        return Vec::new();
    }
    dossier.slack_at = started;
    take_messages(dossier, &found["messages"])
}

/// The issue's change this dossier is now up to date with.
pub fn mark_read(dossier: &mut Dossier, issue: &Issue) {
    dossier.read_for = Some(moment(&issue.updated));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SITE: &str = "https://firma.atlassian.net";

    #[test]
    fn joins_the_new_and_replaces_the_list_of_files() {
        let mut dossier = Dossier::default();
        let first = json!({"summary": "Stare", "comments": [
            {"id": "2", "at": "2026-12-02", "author": "Ola", "text": "Dwa"},
            {"id": "1", "at": "2026-12-01", "author": "Jan", "text": "Raz\u{7}"}],
            "files": [{"name": "stary.pdf", "url": "https://evil.example/stary.pdf"}]});
        apply(&mut dossier, SITE, &first, false, 100.0);
        assert_eq!(dossier.comments[0].text, "Raz");
        assert_eq!(dossier.files[0].url, "", "only files of the own site are linked");
        assert_eq!((dossier.slack_at, dossier.read_at), (0.0, 100.0));

        let second = json!({"summary": "Nowe", "waiting": "Ola czeka\nna opis",
            "comments": [{"id": "2", "at": "2026-12-02", "text": "Dwa, poprawione"}, {"id": "3", "at": "2026-12-03", "text": "Trzy"}],
            "files": [{"name": "nowy.pdf", "url": "https://firma.atlassian.net/rest/api/3/attachment/content/5"}],
            "messages": [{"id": "C1:50.5", "text": "Kiedy?", "mine": false}, {"id": "C1:60.5", "text": "Jutro", "mine": true}]});
        let added = apply(&mut dossier, SITE, &second, true, 200.0);
        let texts: Vec<&str> = dossier.comments.iter().map(|comment| comment.text.as_str()).collect();
        assert_eq!(texts, ["Raz", "Dwa, poprawione", "Trzy"]);
        assert_eq!((dossier.files.len(), dossier.files[0].name.as_str()), (1, "nowy.pdf"));
        assert!(dossier.files[0].url.ends_with("/5"));
        assert_eq!(dossier.waiting, "Ola czeka na opis");
        assert_eq!(dossier.slack_at, 200.0);
        assert_eq!(
            (added.len(), dossier.messages.len()),
            (1, 2),
            "my own message is kept, not news"
        );
        assert_eq!(dossier.messages[0].at, 50.5);
    }

    #[test]
    fn news_during_the_reading_keeps_it_stale() {
        let mut dossier = Dossier {
            stale: true,
            messages: vec![Message {
                id: "C:150.0".into(),
                at: 150.0,
                ..Message::default()
            }],
            ..Dossier::default()
        };
        apply(&mut dossier, SITE, &json!({}), true, 100.0);
        assert!(dossier.stale);
        apply(&mut dossier, SITE, &json!({}), true, 200.0);
        assert!(!dossier.stale);
    }
}
