//! The window's look in the settings: the background (desktop wallpaper, a picked image or
//! solid), the size of everything (automatic for 2K / 4K screens, or fixed) and the quick
//! commands under the conversation - a spoken command as a button, or pausing the listener and
//! showing the console.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::config::Config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QuickAction {
    pub label: String,
    /// "say" (send `text` to Achaja as a command), "pause", "busy" or "console".
    pub kind: String,
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LookForm {
    pub background: String,
    pub background_image: String,
    /// "auto" or a factor such as "1.25".
    pub ui_scale: String,
    /// The window fills the screen (F11 switches).
    pub fullscreen: bool,
    pub quick_actions: Vec<QuickAction>,
}

impl Default for LookForm {
    fn default() -> Self {
        LookForm {
            background: "space".into(),
            background_image: String::new(),
            ui_scale: "auto".into(),
            fullscreen: true,
            quick_actions: defaults("pl"),
        }
    }
}

pub fn defaults(lang: &str) -> Vec<QuickAction> {
    let say = |label: &str, text: &str| QuickAction {
        label: label.into(),
        kind: "say".into(),
        text: text.into(),
    };
    let act = |label: &str, kind: &str| QuickAction {
        label: label.into(),
        kind: kind.into(),
        text: String::new(),
    };
    if lang == "en" {
        vec![
            say("What's new at work", "What's new at work? Check Jira and Slack."),
            say("Morning review", "Run the morning work review now."),
            say("My tasks", "What are my tasks in Jira?"),
            act("Busy", "busy"),
            act("Pause listening", "pause"),
            act("Show console", "console"),
        ]
    } else {
        vec![
            say("Co nowego w pracy", "Co nowego w pracy? Sprawdź Jirę i Slacka."),
            say("Poranny przegląd", "Uruchom teraz poranny przegląd pracy."),
            say("Moje zadania", "Jakie mam zadania w Jirze?"),
            act("Zajęty", "busy"),
            act("Wstrzymaj nasłuch", "pause"),
            act("Pokaż konsolę", "console"),
        ]
    }
}

fn clean(list: Vec<QuickAction>) -> Vec<QuickAction> {
    list.into_iter()
        .filter(|a| {
            !a.label.trim().is_empty()
                && ["say", "pause", "busy", "console"].contains(&a.kind.as_str())
                && (a.kind != "say" || !a.text.trim().is_empty())
        })
        .take(8)
        .map(|a| QuickAction {
            label: a.label.trim().to_string(),
            text: a.text.trim().to_string(),
            kind: a.kind,
        })
        .collect()
}

pub fn load(cfg: &Config) -> LookForm {
    let quick = cfg
        .get("app.quick_actions")
        .and_then(|v| serde_json::from_value::<Vec<QuickAction>>(v.clone()).ok())
        .map(clean);
    LookForm {
        background: crate::wallpaper::mode(cfg),
        background_image: cfg.str_or("app.background_image", ""),
        ui_scale: cfg.str_or("app.ui_scale", "auto"),
        fullscreen: cfg.bool_or("app.fullscreen", true),
        quick_actions: quick.unwrap_or_else(|| defaults(cfg.lang2())),
    }
}

pub fn apply(cfg: &mut Value, f: &LookForm) {
    let scale = if f
        .ui_scale
        .trim()
        .parse::<f64>()
        .is_ok_and(|s| (0.75..=2.5).contains(&s))
    {
        f.ui_scale.trim().to_string()
    } else {
        "auto".to_string()
    };
    let mut app = cfg["app"].as_object().cloned().unwrap_or_default();
    app.insert(
        "background".into(),
        json!(if crate::wallpaper::MODES.contains(&f.background.as_str()) {
            f.background.as_str()
        } else {
            "space"
        }),
    );
    app.insert("fullscreen".into(), json!(f.fullscreen));
    app.insert("background_image".into(), json!(f.background_image.trim()));
    app.insert("ui_scale".into(), json!(scale));
    app.insert("quick_actions".into(), json!(clean(f.quick_actions.clone())));
    cfg["app"] = Value::Object(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_cleaning_and_scale() {
        let mut cfg = json!({"app": {"theme": "dark"}});
        let mut f = LookForm {
            ui_scale: "9".into(),
            ..LookForm::default()
        };
        f.quick_actions.push(QuickAction {
            label: "".into(),
            kind: "say".into(),
            text: "x".into(),
        });
        f.quick_actions.push(QuickAction {
            label: "Zła".into(),
            kind: "rm".into(),
            text: "".into(),
        });
        apply(&mut cfg, &f);
        assert_eq!(cfg["app"]["theme"], "dark");
        assert_eq!(cfg["app"]["ui_scale"], "auto");
        assert_eq!(cfg["app"]["quick_actions"].as_array().map(Vec::len), Some(6));
        let back = load(&Config::new(cfg));
        assert_eq!(back.quick_actions[3].kind, "busy");
        assert_eq!(
            load(&Config::new(json!({"language": "en"}))).quick_actions[0].label,
            "What's new at work"
        );
    }
}
