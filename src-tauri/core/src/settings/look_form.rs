//! The window's look in the settings: the style (Classic violet glass or Orzeł, solid and blue),
//! the profile (IT shows the technical sections, Business hides them), the background (desktop
//! wallpaper, a picked image or solid), the size of everything (automatic for 2K / 4K screens, or
//! fixed) and the quick commands - a spoken command as a button, or pausing the listener and
//! showing the console.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::config::Config;

/// At most this many quick commands are kept.
const MAX_QUICK_ACTIONS: usize = 8;
/// "classic": violet glass over the night sky; "orzel": solid surfaces, blue, its own logo.
pub const STYLES: [&str; 2] = ["classic", "orzel"];
/// "it": every section; "business": without Agents, Terminal, Claude and Log.
pub const PROFILES: [&str; 2] = ["it", "business"];

/// The value when it is one of `known`, else the first of them.
fn known(value: &str, known: &[&str]) -> String {
    let value = value.trim();
    known.iter().find(|x| **x == value).unwrap_or(&known[0]).to_string()
}

/// A fixed size outside this range would make the window unusable, so it falls back to "auto".
const SCALE_RANGE: std::ops::RangeInclusive<f64> = 0.75..=2.5;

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
    pub style: String,
    pub profile: String,
    pub background: String,
    pub background_image: String,
    /// How much a picture behind the panels is darkened (or lightened in the light theme), 0-80 %.
    #[serde(default = "default_dim")]
    pub background_dim: u32,
    /// "auto" or a factor such as "1.25".
    pub ui_scale: String,
    /// The window fills the screen (F11 switches).
    pub fullscreen: bool,
    pub quick_actions: Vec<QuickAction>,
}

/// The veil over a picture: the old fixed one by default; more than 80 % would hide the picture.
const DEFAULT_DIM: u32 = 45;
const MAX_DIM: u32 = 80;

fn default_dim() -> u32 {
    DEFAULT_DIM
}

impl Default for LookForm {
    fn default() -> Self {
        LookForm {
            style: STYLES[0].into(),
            profile: PROFILES[0].into(),
            background: "space".into(),
            background_image: String::new(),
            background_dim: DEFAULT_DIM,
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
        .filter(|action| {
            !action.label.trim().is_empty()
                && ["say", "pause", "busy", "console"].contains(&action.kind.as_str())
                && (action.kind != "say" || !action.text.trim().is_empty())
        })
        .take(MAX_QUICK_ACTIONS)
        .map(|action| QuickAction {
            label: action.label.trim().to_string(),
            text: action.text.trim().to_string(),
            kind: action.kind,
        })
        .collect()
}

pub fn load(config: &Config) -> LookForm {
    let quick = config
        .get("app.quick_actions")
        .and_then(|value| serde_json::from_value::<Vec<QuickAction>>(value.clone()).ok())
        .map(clean);
    LookForm {
        style: known(&config.str_or("app.style", STYLES[0]), &STYLES),
        profile: known(&config.str_or("app.profile", PROFILES[0]), &PROFILES),
        background: crate::wallpaper::mode(config),
        background_image: config.str_or("app.background_image", ""),
        background_dim: (config.f64_or("app.background_dim", f64::from(DEFAULT_DIM)) as u32).min(MAX_DIM),
        ui_scale: config.str_or("app.ui_scale", "auto"),
        fullscreen: config.bool_or("app.fullscreen", true),
        quick_actions: quick.unwrap_or_else(|| defaults(config.lang2())),
    }
}

pub fn apply(config: &mut Value, form: &LookForm) {
    let fixed_scale = form.ui_scale.trim();
    let scale_valid = fixed_scale
        .parse::<f64>()
        .is_ok_and(|factor| SCALE_RANGE.contains(&factor));
    let scale = if scale_valid { fixed_scale } else { "auto" };
    let known_background = crate::wallpaper::MODES.contains(&form.background.as_str());
    let background = if known_background {
        form.background.as_str()
    } else {
        "space"
    };
    let mut app = config["app"].as_object().cloned().unwrap_or_default();
    app.insert("style".into(), json!(known(&form.style, &STYLES)));
    app.insert("profile".into(), json!(known(&form.profile, &PROFILES)));
    app.insert("background".into(), json!(background));
    app.insert("fullscreen".into(), json!(form.fullscreen));
    app.insert("background_image".into(), json!(form.background_image.trim()));
    app.insert("background_dim".into(), json!(form.background_dim.min(MAX_DIM)));
    app.insert("ui_scale".into(), json!(scale));
    app.insert("quick_actions".into(), json!(clean(form.quick_actions.clone())));
    config["app"] = Value::Object(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_cleaning_and_scale() {
        let mut config = json!({"app": {"theme": "dark"}});
        let mut form = LookForm {
            ui_scale: "9".into(),
            ..LookForm::default()
        };
        form.quick_actions.push(QuickAction {
            label: "".into(),
            kind: "say".into(),
            text: "x".into(),
        });
        form.quick_actions.push(QuickAction {
            label: "Zła".into(),
            kind: "rm".into(),
            text: "".into(),
        });
        apply(&mut config, &form);
        assert_eq!(config["app"]["theme"], "dark");
        assert_eq!(config["app"]["ui_scale"], "auto");
        assert_eq!(
            (config["app"]["style"].as_str(), config["app"]["profile"].as_str()),
            (Some("classic"), Some("it"))
        );
        let orzel = load(&Config::new(json!({"app": {"style": "orzel", "profile": "business"}})));
        assert_eq!((orzel.style.as_str(), orzel.profile.as_str()), ("orzel", "business"));
        assert_eq!(
            load(&Config::new(json!({"app": {"style": "zielony"}}))).style,
            "classic"
        );
        assert_eq!(config["app"]["quick_actions"].as_array().map(Vec::len), Some(6));
        let back = load(&Config::new(config));
        assert_eq!(back.quick_actions[3].kind, "busy");
        assert_eq!(
            load(&Config::new(json!({"language": "en"}))).quick_actions[0].label,
            "What's new at work"
        );
    }
}
