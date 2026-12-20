//! Writing the settings window's form back: config.json (keeping every key the form does not
//! show), the Home Assistant token, .mcp.json and the MCP server's switch in
//! .claude\settings.local.json.

use serde_json::{json, Map, Value};

use super::form::{AccountForm, PhoneForm, SettingsForm};
use crate::connectors::local::{LocalServer, Pair};
use crate::error::Result;
use crate::json::{read_value, write_text};
use crate::paths::Paths;

const IMAP_PORT: u16 = 993;
/// Minutes before an event the phone is told about it, when the form leaves it at 0.
const CALENDAR_MINUTES: f64 = 15.0;

fn split(list: &str) -> Vec<String> {
    list.replace('\n', ",")
        .split(',')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

fn obj<'a>(value: &'a mut Value, key: &str) -> &'a mut Map<String, Value> {
    if !value[key].is_object() {
        value[key] = json!({});
    }
    match value.get_mut(key) {
        Some(Value::Object(map)) => map,
        _ => unreachable!("set to an object above"),
    }
}

fn output_names(lang: &str) -> (&'static str, &'static str) {
    if lang == "pl" {
        ("słuchawki", "głośnik")
    } else {
        ("headphones", "speaker")
    }
}

/// The name of the first output of a kind ("local", "cast").
fn output_of(outputs: &Map<String, Value>, kind: &str) -> Option<String> {
    outputs
        .iter()
        .find(|(_, output)| output["type"] == kind)
        .map(|(name, _)| name.clone())
}

fn apply_voice(config: &mut Value, form: &SettingsForm) {
    obj(config, "wake").insert("microphone".into(), json!(form.voice.microphone));
    let voice = obj(config, "voice");
    if !form.voice.rate.trim().is_empty() {
        voice.insert("rate".into(), json!(form.voice.rate.trim()));
    }
    let mut outputs = voice
        .get("outputs")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let (local_default, cast_default) = output_names(&form.language);

    let local_name = output_of(&outputs, "local").unwrap_or_else(|| local_default.to_string());
    let local = outputs
        .entry(local_name.clone())
        .or_insert_with(|| json!({"type": "local", "aliases": []}));
    local["device"] = json!(form.voice.local_device);

    let mut cast_name = output_of(&outputs, "cast");
    let cast_wanted = form.voice.cast_enabled && !form.voice.cast_host.trim().is_empty();
    if cast_wanted {
        let name = cast_name.clone().unwrap_or_else(|| cast_default.to_string());
        let cast = outputs
            .entry(name.clone())
            .or_insert_with(|| json!({"type": "cast", "aliases": []}));
        cast["name"] = json!(form.voice.cast_name);
        cast["host"] = json!(form.voice.cast_host.trim());
        cast_name = Some(name);
    } else if let Some(name) = cast_name.take() {
        outputs.remove(&name);
    }

    let default = match (&cast_name, form.voice.default_cast) {
        (Some(cast), true) => cast.clone(),
        _ => local_name,
    };
    voice.insert("outputs".into(), Value::Object(outputs));
    voice.insert("default_output".into(), json!(default));
}

fn apply_phone(config: &mut Value, phone: &PhoneForm) {
    let media_stream = if phone.silent_override { "alarm_stream_max" } else { "" };
    let calendar_minutes = if phone.calendar_minutes > 0.0 {
        phone.calendar_minutes.clamp(1.0, 120.0)
    } else {
        CALENDAR_MINUTES
    };
    let section = obj(config, "phone_alerts");
    for (key, value) in [
        ("enabled", json!(phone.enabled)),
        ("notify_service", json!(phone.notify_service.trim())),
        ("push", json!(phone.push)),
        ("voice", json!(phone.voice)),
        ("media_stream", json!(media_stream)),
        ("voice_hours", json!(phone.voice_hours.trim())),
        ("gmail", json!(phone.gmail)),
        ("imap", json!(phone.imap)),
        ("calendar", json!(phone.calendar)),
        ("calendar_minutes", json!(calendar_minutes)),
    ] {
        section.insert(key.into(), value);
    }
}

fn apply_ha(paths: &Paths, config: &mut Value, form: &SettingsForm) -> Result<()> {
    if !form.ha.enabled {
        return Ok(());
    }
    let url = form.ha.url.trim().trim_end_matches('/').to_string();
    obj(config, "home_assistant").insert("url".into(), json!(url));
    if !form.ha.token.trim().is_empty() {
        write_text(&paths.ha_token(), form.ha.token.trim())?;
    }
    // only the home-assistant entry: the user's other servers in .mcp.json stay as they are
    let template = read_value(&paths.bundled("claude/mcp.example.json"));
    let auth = template["mcpServers"]["home-assistant"]["headers"]["Authorization"]
        .as_str()
        .unwrap_or("Bearer ${HA_TOKEN}")
        .to_string();
    let ha = LocalServer {
        name: "home-assistant".into(),
        kind: "http".into(),
        url: format!("{url}/api/mcp"),
        headers: vec![Pair {
            key: "Authorization".into(),
            value: auth,
            secret: false,
            has_value: false,
        }],
        enabled: true,
        ..LocalServer::default()
    };
    crate::connectors::local::save(paths, &ha, None)?;
    apply_phone(config, &form.ha.phone);
    Ok(())
}

/// One account as saved: the form's fields over the saved entry (which keeps smtp_*, handling
/// and the password when the form leaves it empty).
fn account_entry(row: &AccountForm, saved: &[Value]) -> Value {
    let key = |account: &Value| {
        format!(
            "{}@{}",
            account["user"].as_str().unwrap_or(""),
            account["host"].as_str().unwrap_or("")
        )
    };
    let previous = saved
        .iter()
        .find(|account| key(account) == row.key)
        .cloned()
        .unwrap_or(json!({}));
    let mut account = previous.as_object().cloned().unwrap_or_default();
    for (field, value) in [
        ("name", &row.name),
        ("host", &row.host),
        ("user", &row.user),
        ("display_name", &row.display_name),
        ("signature", &row.signature),
    ] {
        account.insert(field.into(), json!(value.trim()));
    }
    let port = if row.port > 0 { row.port } else { IMAP_PORT };
    let security = if row.security.is_empty() { "ssl" } else { &row.security };
    let password = if row.password.is_empty() {
        previous["password"].as_str().unwrap_or("").to_string()
    } else {
        row.password.clone()
    };
    account.insert("port".into(), json!(port));
    account.insert("security".into(), json!(security));
    account.insert("password".into(), json!(password));
    for field in ["display_name", "signature"] {
        if account.get(field).and_then(Value::as_str) == Some("") {
            account.remove(field);
        }
    }
    Value::Object(account)
}

fn apply_mail(config: &mut Value, form: &SettingsForm) {
    let saved: Vec<Value> = config["mail"]["accounts"].as_array().cloned().unwrap_or_default();
    let accounts: Vec<Value> = form
        .mail
        .accounts
        .iter()
        .filter(|row| !row.user.trim().is_empty() && !row.host.trim().is_empty())
        .map(|row| account_entry(row, &saved))
        .collect();
    let mail_form = &form.mail;
    let announce: Vec<&String> = mail_form
        .announce
        .iter()
        .filter(|category| crate::mail::accounts::CATEGORIES.contains(&category.as_str()))
        .collect();
    let mail = obj(config, "mail");
    for (key, value) in [
        ("enabled", json!(mail_form.enabled && !accounts.is_empty())),
        ("important_hint", json!(mail_form.important_hint)),
        ("quiet_hours", json!(mail_form.quiet_hours)),
        ("delete_after_days", json!(mail_form.delete_after_days)),
        ("important_senders", json!(split(&mail_form.important_senders))),
        ("ignored_senders", json!(split(&mail_form.ignored_senders))),
        ("digest_at", json!(split(&mail_form.digest_at))),
        ("announce", json!(announce)),
        ("accounts", json!(accounts)),
    ] {
        mail.insert(key.into(), value);
    }
}

fn apply_app(config: &mut Value, form: &SettingsForm) {
    let achaja = obj(config, "achaja");
    for (key, value) in [("model", &form.model), ("effort", &form.effort)] {
        if !value.is_empty() {
            achaja.insert(key.into(), json!(value));
        }
    }
    let app = obj(config, "app");
    for (key, value) in [
        ("update_check", form.app.update_check),
        ("update_install_on_quit", form.app.update_install_on_quit),
        ("show_console_on_prompt", form.app.show_console_on_prompt),
        ("own_claude_account", form.app.own_claude_account),
    ] {
        app.insert(key.into(), json!(value));
    }
    if ["auto", "light", "dark"].contains(&form.theme.as_str()) {
        app.insert("theme".into(), json!(form.theme));
    }
}

pub fn apply(paths: &Paths, form: &SettingsForm) -> Result<Value> {
    let mut config = crate::config::load_raw(paths)?;
    if !config.is_object() {
        config = json!({});
    }
    config["language"] = json!(form.language);
    apply_app(&mut config, form);
    apply_voice(&mut config, form);
    let roots: Vec<&str> = form
        .project_roots
        .iter()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .collect();
    obj(&mut config, "agents").insert("project_roots".into(), json!(roots));
    apply_ha(paths, &mut config, form)?;
    apply_mail(&mut config, form);
    super::news_form::apply(&mut config, &form.news);
    super::look_form::apply(&mut config, &form.look);
    super::work_form::apply(&mut config, &form.gmail, &form.bridge);
    crate::config::save_raw(paths, &config)?;
    crate::news::morning::sync(paths, &form.news);
    Ok(config)
}
