//! Voice outputs from config.json (voice.outputs): a local device (headphones) or a Google Cast
//! speaker, the current choice in state\voice_output.json ("--once" returns to the default after
//! one answer), and the `achaja output` command.

use serde_json::{json, Value};

use crate::config::Config;
use crate::json::{read_json, remove, write_json};
use crate::paths::Paths;
use crate::state::VOICE_OUTPUT;
use crate::text::fold;

#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    pub name: String,
    pub kind: String, // "local" | "cast"
    pub device: String,
    pub cast_name: String,
    pub host: String,
    pub aliases: Vec<String>,
}

fn parse(name: &str, entry: &Value) -> Output {
    let text = |key: &str| entry.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    Output {
        name: name.to_string(),
        kind: if text("type") == "cast" {
            "cast".into()
        } else {
            "local".into()
        },
        device: text("device"),
        cast_name: text("name"),
        host: text("host"),
        aliases: entry
            .get("aliases")
            .and_then(Value::as_array)
            .map(|aliases| aliases.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            .unwrap_or_default(),
    }
}

/// All outputs (in config order) and the default one's name.
pub fn outputs(config: &Config) -> (Vec<Output>, String) {
    let mut list: Vec<Output> = match config.get("voice.outputs") {
        Some(Value::Object(map)) => map.iter().map(|(name, entry)| parse(name, entry)).collect(),
        _ => Vec::new(),
    };
    if list.is_empty() {
        let device = config.str_or("voice.output_device", "");
        list.push(Output {
            name: "słuchawki".into(),
            kind: "local".into(),
            device,
            ..empty()
        });
    }
    let default = config.str_or("voice.default_output", &list[0].name);
    (list, default)
}

fn empty() -> Output {
    Output {
        name: String::new(),
        kind: String::new(),
        device: String::new(),
        cast_name: String::new(),
        host: String::new(),
        aliases: Vec::new(),
    }
}

/// The output to speak on now.
pub fn current(paths: &Paths, config: &Config) -> Output {
    let (list, default) = outputs(config);
    let chosen = read_json(&paths.state_file(VOICE_OUTPUT), Value::Null)
        .get("output")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| default.clone());
    list.iter()
        .find(|output| output.name == chosen)
        .or_else(|| list.iter().find(|output| output.name == default))
        .cloned()
        .unwrap_or_else(|| list[0].clone())
}

/// After a one-time switch (--once) the next answer goes to the default again.
pub fn consume_once(paths: &Paths) {
    let file = paths.state_file(VOICE_OUTPUT);
    if read_json(&file, Value::Null).get("once").and_then(Value::as_bool) == Some(true) {
        remove(&file);
    }
}

/// The output a spoken name refers to ("głośnik", "speaker", part of the speaker's name).
pub fn find<'a>(list: &'a [Output], wanted: &str) -> Option<&'a Output> {
    let wanted = fold(wanted);
    let matches = |name: &str| fold(name).contains(&wanted);
    list.iter().find(|output| {
        matches(&output.name)
            || (!output.cast_name.is_empty() && matches(&output.cast_name))
            || output.aliases.iter().any(|alias| matches(alias))
    })
}

pub fn set(paths: &Paths, name: &str, once: bool) {
    let _ = write_json(
        &paths.state_file(VOICE_OUTPUT),
        &json!({ "output": name, "once": once }),
    );
}

pub fn reset(paths: &Paths) {
    remove(&paths.state_file(VOICE_OUTPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_by_alias_without_polish_letters() {
        let config = Config::new(json!({"voice": {"outputs": {
            "słuchawki": {"type": "local"},
            "głośnik": {"type": "cast", "name": "Kitchen", "host": "1.2.3.4", "aliases": ["google home"]}
        }}}));
        let (list, default) = outputs(&config);
        assert_eq!(default, "słuchawki");
        assert_eq!(
            find(&list, "glosnik").map(|output| output.host.as_str()),
            Some("1.2.3.4")
        );
        assert_eq!(
            find(&list, "Google Home").map(|output| output.kind.as_str()),
            Some("cast")
        );
        assert_eq!(
            find(&list, "kitchen").map(|output| output.name.as_str()),
            Some("głośnik")
        );
    }
}
