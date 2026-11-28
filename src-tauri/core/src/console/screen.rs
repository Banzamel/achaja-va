//! What the hidden Claude Code console shows: recording ("● REC"), the text in the prompt box
//! (also while it is being dictated), the activity line ("✻ Pondering… (12s · esc to interrupt)")
//! and choice dialogs. The texts it looks for can be changed in config.json (wake.screen_text)
//! when Claude Code changes its interface.

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;
use serde_json::Value;

use crate::config::Config;

#[derive(Debug, Clone, PartialEq)]
pub struct Markers {
    pub recording: Vec<String>,
    pub dialog: Vec<String>,
    pub busy: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Screen {
    pub lines: Vec<String>,
    pub rec: bool,
    pub input: String,
    pub activity: String,
    pub busy: bool,
    pub dialog: bool,
}

/// How far from the bottom (non-empty lines) each sign is looked for: older lines are history.
const RECORDING_LINES: usize = 6;
const BUSY_LINES: usize = 8;
const DIALOG_LINES: usize = 16;
/// Lines above the prompt box searched for the activity line.
const ACTIVITY_LINES: usize = 12;
/// Two horizontal lines further apart than this do not frame the prompt box.
const BOX_MAX_LINES: usize = 12;

static SEPARATOR: OnceLock<Option<Regex>> = OnceLock::new();
static SPINNER: OnceLock<Option<Regex>> = OnceLock::new();
static PROMPT: OnceLock<Option<Regex>> = OnceLock::new();
static NOISE: OnceLock<Option<Regex>> = OnceLock::new();

fn strings(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}

pub fn markers(config: &Config) -> Markers {
    let mut markers = Markers {
        recording: strings(&["● REC", "REC · "]),
        dialog: strings(&[
            "Enter to confirm",
            "Esc to cancel",
            "Do you want to",
            "❯ 1.",
            "Do you trust",
        ]),
        busy: strings(&["esc to interrupt"]),
    };
    let old = config.strs("wake.recording_markers"); // an older name of the setting
    if !old.is_empty() {
        markers.recording = old;
    }
    if let Some(Value::Object(custom)) = config.get("wake.screen_text") {
        let list = |value: &Value| {
            value.as_array().map(|items| {
                items
                    .iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect::<Vec<_>>()
            })
        };
        if let Some(texts) = custom.get("recording").and_then(list) {
            markers.recording = texts;
        }
        if let Some(texts) = custom.get("dialog").and_then(list) {
            markers.dialog = texts;
        }
        if let Some(texts) = custom.get("busy").and_then(list) {
            markers.busy = texts;
        }
    }
    markers
}

fn cached_regex(cell: &'static OnceLock<Option<Regex>>, pattern: &str) -> Option<&'static Regex> {
    cell.get_or_init(|| Regex::new(pattern).ok()).as_ref()
}

fn tail<'a>(lines: &'a [&'a str], count: usize) -> &'a [&'a str] {
    &lines[lines.len().saturating_sub(count)..]
}

fn any_in(lines: &[&str], marks: &[String]) -> bool {
    lines
        .iter()
        .any(|line| marks.iter().any(|mark| line.contains(mark.as_str())))
}

/// The indexes of the last two horizontal lines.
fn last_separators(body: &[&str]) -> Option<(usize, usize)> {
    let separator = cached_regex(&SEPARATOR, r"^\s*─{8,}");
    let separators: Vec<usize> = body
        .iter()
        .enumerate()
        .filter(|(_, line)| separator.is_some_and(|pattern| pattern.is_match(line)))
        .map(|(i, _)| i)
        .collect();
    let &[.., top, bottom] = separators.as_slice() else {
        return None;
    };
    Some((top, bottom))
}

/// The text typed or dictated into the prompt box (empty for the hint of an empty box).
fn box_input(lines: &[&str]) -> String {
    let joined = lines.iter().map(|line| line.trim()).collect::<Vec<_>>().join(" ");
    let joined =
        cached_regex(&PROMPT, r"^[>❯]\s?").map_or(joined.clone(), |pattern| pattern.replace(&joined, "").into_owned());
    let joined = cached_regex(&NOISE, r"[▀-▟\x00-\x1f]")
        .map_or(joined.clone(), |pattern| pattern.replace_all(&joined, "").into_owned());
    let input = joined.trim().to_string();
    if input.starts_with("Try \"") {
        return String::new();
    }
    input
}

/// The spinner line ("✻ Pondering… (12s)") without the busy hints.
fn activity(above: &[&str], busy_marks: &[String]) -> String {
    let spinner = cached_regex(&SPINNER, r"^\s*[^\w\s]\s+\w[^()]*…");
    let mut activity = tail(above, ACTIVITY_LINES)
        .iter()
        .rev()
        .find(|line| spinner.is_some_and(|pattern| pattern.is_match(line)))
        .map(|line| line.trim().to_string())
        .unwrap_or_default();
    for mark in busy_marks {
        if let Ok(pattern) = Regex::new(&format!(r"\s*·?\s*{}", regex::escape(mark))) {
            activity = pattern.replace_all(&activity, "").into_owned();
        }
    }
    activity.replace("()", "").trim_matches([' ', '·']).to_string()
}

pub fn parse(lines: &[String], markers: &Markers) -> Screen {
    let mut body: Vec<&str> = lines.iter().map(String::as_str).collect();
    while body.last().is_some_and(|line| line.trim().is_empty()) {
        body.pop();
    }
    let nonempty: Vec<&str> = body.iter().copied().filter(|line| !line.trim().is_empty()).collect();
    let rec = any_in(tail(&nonempty, RECORDING_LINES), &markers.recording);

    // the prompt box lies between the last two horizontal lines
    let separators = last_separators(&body);
    let input = separators
        .filter(|(top, bottom)| bottom - top <= BOX_MAX_LINES)
        .map(|(top, bottom)| box_input(&body[top + 1..bottom]))
        .unwrap_or_default();
    let above: &[&str] = match separators {
        Some((top, _)) => &body[..top],
        None => &body,
    };

    let activity = activity(above, &markers.busy);
    let busy = !activity.is_empty() || any_in(tail(&nonempty, BUSY_LINES), &markers.busy);
    let dialog = !rec && any_in(tail(&nonempty, DIALOG_LINES), &markers.dialog);
    Screen {
        lines: body.iter().map(|line| line.to_string()).collect(),
        rec,
        input,
        activity,
        busy,
        dialog,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> Markers {
        markers(&Config::new(serde_json::json!({})))
    }

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_string).collect()
    }

    #[test]
    fn reads_dictated_text_and_recording() {
        let screen = parse(
            &lines("history\n──────────────────\n> otwórz kalkulator ▄▆\n──────────────────\n  ● REC · tap to send\n"),
            &defaults(),
        );
        assert!(screen.rec);
        assert_eq!(screen.input, "otwórz kalkulator");
        assert!(!screen.dialog);
    }

    #[test]
    fn reads_activity_and_dialog() {
        let screen = parse(
            &lines("✻ Pondering… (12s · esc to interrupt)\n──────────\n> \n──────────\n"),
            &defaults(),
        );
        assert_eq!(screen.activity, "✻ Pondering… (12s)");
        assert!(screen.busy);
        let dialog = parse(
            &lines("Do you want to proceed?\n❯ 1. Yes\n  2. No\nEsc to cancel\n"),
            &defaults(),
        );
        assert!(dialog.dialog);
    }

    #[test]
    fn empty_box_hint_is_no_input() {
        let screen = parse(
            &lines("──────────\n> Try \"fix lint errors\"\n──────────\n"),
            &defaults(),
        );
        assert_eq!(screen.input, "");
    }
}
