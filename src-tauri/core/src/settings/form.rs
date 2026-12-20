//! What the settings window edits, read from config.json. Passwords and the Home Assistant
//! token never go to the window: it only learns whether one is saved, and an empty field when
//! saving means "unchanged".

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::Config;
use crate::paths::Paths;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppFlags {
    pub update_check: bool,
    pub update_install_on_quit: bool,
    pub show_console_on_prompt: bool,
    /// Claude Code on Achaja's own account (data/claude-account), not the terminal's.
    #[serde(default)]
    pub own_claude_account: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VoiceForm {
    pub microphone: String,
    pub local_device: String,
    pub rate: String,
    pub cast_enabled: bool,
    pub cast_name: String,
    pub cast_host: String,
    pub default_cast: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PhoneForm {
    pub enabled: bool,
    pub notify_service: String,
    pub push: bool,
    pub voice: bool,
    pub silent_override: bool,
    pub voice_hours: String,
    #[serde(default)]
    pub gmail: bool,
    #[serde(default)]
    pub imap: bool,
    #[serde(default)]
    pub calendar: bool,
    #[serde(default)]
    pub calendar_minutes: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HaForm {
    pub enabled: bool,
    pub url: String,
    #[serde(default)]
    pub token: String,
    pub has_token: bool,
    pub phone: PhoneForm,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccountForm {
    pub key: String,
    pub name: String,
    pub user: String,
    pub host: String,
    pub port: u16,
    pub security: String,
    pub display_name: String,
    pub signature: String,
    #[serde(default)]
    pub password: String,
    pub has_password: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MailForm {
    pub enabled: bool,
    pub important_hint: String,
    pub quiet_hours: String,
    pub delete_after_days: u32,
    pub important_senders: String,
    pub ignored_senders: String,
    pub digest_at: String,
    pub announce: Vec<String>,
    pub accounts: Vec<AccountForm>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SettingsForm {
    pub language: String,
    pub model: String,
    pub effort: String,
    pub theme: String,
    pub app: AppFlags,
    pub voice: VoiceForm,
    pub project_roots: Vec<String>,
    pub ha: HaForm,
    pub mail: MailForm,
    #[serde(default)]
    pub news: super::news_form::NewsForm,
    #[serde(default)]
    pub look: super::look_form::LookForm,
    #[serde(default)]
    pub gmail: super::work_form::GmailForm,
    #[serde(default)]
    pub bridge: super::work_form::BridgeForm,
    /// Achaja starts with Windows (the HKCU Run entry, handled by the window process).
    #[serde(default)]
    pub autostart: bool,
    /// config.json existed before: the window shows the sections, not the first-run wizard.
    #[serde(default)]
    pub editing: bool,
}

const IMAP_PORT: u64 = 993;

fn first_output(config: &Config, kind: &str) -> Option<(String, Value)> {
    config
        .get("voice.outputs")?
        .as_object()?
        .iter()
        .find(|(_, output)| output["type"] == kind)
        .map(|(name, output)| (name.clone(), output.clone()))
}

fn joined(config: &Config, path: &str) -> String {
    config.strs(path).join(", ")
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or("").to_string()
}

/// The mail accounts without their passwords (the example account of the template is left out).
fn accounts(config: &Config) -> Vec<AccountForm> {
    config
        .get("mail.accounts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter(|account| !text(account, "host").ends_with("example.com"))
        .map(|account| AccountForm {
            key: format!("{}@{}", text(account, "user"), text(account, "host")),
            name: text(account, "name"),
            user: text(account, "user"),
            host: text(account, "host"),
            port: account["port"].as_u64().unwrap_or(IMAP_PORT) as u16,
            security: Some(text(account, "security"))
                .filter(|x| !x.is_empty())
                .unwrap_or_else(|| "ssl".into()),
            display_name: text(account, "display_name"),
            signature: text(account, "signature"),
            password: String::new(),
            has_password: !text(account, "password").is_empty(),
        })
        .collect()
}

fn voice_form(config: &Config) -> VoiceForm {
    let local = first_output(config, "local");
    let cast = first_output(config, "cast");
    let cast_field = |key: &str| cast.as_ref().map(|(_, output)| text(output, key)).unwrap_or_default();
    VoiceForm {
        microphone: config.str_or("wake.microphone", ""),
        local_device: local
            .as_ref()
            .map(|(_, output)| text(output, "device"))
            .unwrap_or_default(),
        rate: config.str_or("voice.rate", "+15%"),
        cast_enabled: cast.is_some(),
        cast_name: cast_field("name"),
        cast_host: cast_field("host"),
        default_cast: cast
            .as_ref()
            .is_some_and(|(name, _)| config.str_or("voice.default_output", "") == *name),
    }
}

fn phone_form(config: &Config) -> PhoneForm {
    PhoneForm {
        enabled: config.bool_or("phone_alerts.enabled", false),
        notify_service: config.str_or("phone_alerts.notify_service", ""),
        push: config.bool_or("phone_alerts.push", true),
        voice: config.bool_or("phone_alerts.voice", true),
        silent_override: !config
            .str_or("phone_alerts.media_stream", "alarm_stream_max")
            .is_empty(),
        voice_hours: config.str_or("phone_alerts.voice_hours", "08:00-22:00"),
        gmail: config.bool_or("phone_alerts.gmail", true),
        imap: config.bool_or("phone_alerts.imap", true),
        calendar: config.bool_or("phone_alerts.calendar", false),
        calendar_minutes: config.f64_or("phone_alerts.calendar_minutes", 15.0),
    }
}

fn mail_form(config: &Config) -> MailForm {
    let accounts = accounts(config);
    let announce = config
        .get("mail.announce")
        .map(|_| config.strs("mail.announce"))
        .unwrap_or_else(|| vec!["important".into(), "threat".into()]);
    MailForm {
        enabled: config.bool_or("mail.enabled", false) || accounts.is_empty(),
        important_hint: config.str_or("mail.important_hint", ""),
        quiet_hours: config.str_or("mail.quiet_hours", ""),
        delete_after_days: config.f64_or("mail.delete_after_days", 7.0) as u32,
        important_senders: joined(config, "mail.important_senders"),
        ignored_senders: joined(config, "mail.ignored_senders"),
        digest_at: joined(config, "mail.digest_at"),
        announce,
        accounts,
    }
}

pub fn load(paths: &Paths, raw: &Value, editing: bool) -> SettingsForm {
    let config = Config::new(raw.clone());
    let flag = |key: &str| config.bool_or(&format!("app.{key}"), true);
    let token = crate::json::read_text(&paths.ha_token()).unwrap_or_default();
    SettingsForm {
        language: config.language(),
        model: config.str_or("achaja.model", "sonnet"),
        effort: config.str_or("achaja.effort", "low"),
        theme: config.str_or("app.theme", "auto"),
        app: AppFlags {
            update_check: flag("update_check"),
            update_install_on_quit: flag("update_install_on_quit"),
            show_console_on_prompt: flag("show_console_on_prompt"),
            own_claude_account: config.bool_or("app.own_claude_account", false),
        },
        voice: voice_form(&config),
        project_roots: config.strs("agents.project_roots"),
        ha: HaForm {
            enabled: paths.mcp().exists(),
            url: config.str_or("home_assistant.url", ""),
            token: String::new(),
            has_token: !token.trim().is_empty(),
            phone: phone_form(&config),
        },
        mail: mail_form(&config),
        news: super::news_form::load(&config),
        look: super::look_form::load(&config),
        gmail: super::work_form::load_gmail(&config),
        bridge: super::work_form::load_bridge(&config),
        editing,
        autostart: false,
    }
}
