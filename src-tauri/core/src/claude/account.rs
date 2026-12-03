//! The signed-in Claude account and the plan's usage windows (the same reading as /usage in
//! Claude Code, with Claude Code's own token from ~/.claude/.credentials.json; the token is never
//! printed or stored). The last answer is kept for a minute; when the server says "too many
//! requests" (HTTP 429) nobody asks again for a few minutes and the last reading stands.

use serde::Serialize;
use serde_json::{json, Value};

use super::trust::{claude_home, global_config};
use crate::error::{AppError, Result};
use crate::json::{now, num, read_json, read_value, write_json};
use crate::paths::Paths;

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
const USAGE_TTL: f64 = 60.0;
/// After HTTP 429: how long every process (the window, the token guard) waits before asking again.
const USAGE_BACKOFF: f64 = 300.0;
const TOO_MANY_REQUESTS: u16 = 429;
const HTTP_TIMEOUT_SECONDS: u64 = 15;

#[derive(Debug, Clone, Default, Serialize)]
pub struct Account {
    pub email: String,
    pub name: String,
    pub org: String,
    pub plan: String,
    pub logged_in: bool,
    /// Achaja's own account (data/claude-account), not the terminal's.
    pub own: bool,
}

#[derive(Debug, Clone, Default, Serialize, serde::Deserialize, PartialEq)]
pub struct UsageWindow {
    pub key: String,
    pub percent: f64,
    pub resets_at: Option<String>,
    /// Dollars spent and the monthly limit, for plans billed by money (spend.rs).
    #[serde(default)]
    pub spent: Option<f64>,
    #[serde(default)]
    pub limit: Option<f64>,
}

/// .credentials.json on Windows; on macOS the login keychain (the file is a fallback there).
fn credentials() -> Value {
    let file = read_value(&claude_home().join(".credentials.json"));
    let stored = if file.is_null() {
        super::keychain::credentials()
    } else {
        file
    };
    stored.get("claudeAiOauth").cloned().unwrap_or(Value::Null)
}

/// "Max 5x", "Pro"... from the subscription type and the rate-limit tier.
pub fn plan_name(subscription: &str, tier: &str) -> String {
    let base = match subscription.to_lowercase().as_str() {
        "" => return String::new(),
        "max" => "Max".to_string(),
        "pro" => "Pro".into(),
        "team" => "Team".into(),
        "enterprise" => "Enterprise".into(),
        "free" => "Free".into(),
        other => crate::text::cap(other),
    };
    let times = regex::Regex::new(r"max_(\d+)x")
        .ok()
        .and_then(|r| r.captures(tier).map(|c| c[1].to_string()));
    match times {
        Some(n) if base == "Max" => format!("Max {n}x"),
        _ => base,
    }
}

pub fn account() -> Account {
    let profile = read_value(&global_config())
        .get("oauthAccount")
        .cloned()
        .unwrap_or(Value::Null);
    let credentials = credentials();
    let text = |value: &Value, key: &str| value.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    let subscription = if text(&credentials, "subscriptionType").is_empty() {
        text(&profile, "subscriptionType")
    } else {
        text(&credentials, "subscriptionType")
    };
    Account {
        email: text(&profile, "emailAddress"),
        name: text(&profile, "displayName"),
        org: text(&profile, "organizationName"),
        plan: plan_name(&subscription, &text(&credentials, "rateLimitTier")),
        logged_in: !text(&credentials, "accessToken").is_empty(),
        own: false,
    }
}

/// The 5-hour and 7-day windows (and their per-model variants) from the usage answer.
pub fn parse_usage(raw: &Value) -> Vec<UsageWindow> {
    let mut windows: Vec<UsageWindow> = raw
        .as_object()
        .map(|o| {
            o.iter()
                .filter(|(k, v)| {
                    (k.starts_with("five_hour") || k.starts_with("seven_day")) && v["utilization"].is_number()
                })
                .map(|(k, v)| UsageWindow {
                    key: k.clone(),
                    percent: v["utilization"].as_f64().unwrap_or(0.0),
                    resets_at: v["resets_at"].as_str().map(str::to_string),
                    ..UsageWindow::default()
                })
                .collect()
        })
        .unwrap_or_default();
    let order = |k: &str| {
        if k == "five_hour" {
            0
        } else if k == "seven_day" {
            1
        } else {
            2
        }
    };
    windows.sort_by(|a, b| (order(&a.key), &a.key).cmp(&(order(&b.key), &b.key)));
    windows.extend(super::spend::monthly(raw));
    windows
}

pub async fn usage(paths: &Paths, force: bool) -> Result<Vec<UsageWindow>> {
    let cache_file = paths.state_file("claude_usage.json");
    let cache = read_value(&cache_file);
    let cached = serde_json::from_value::<Vec<UsageWindow>>(cache["windows"].clone()).ok();
    let fresh = now() - num(&cache, "at") < USAGE_TTL;
    let waiting = now() < num(&cache, "retry_at");
    if let Some(windows) = cached.clone().filter(|_| waiting || (fresh && !force)) {
        return Ok(windows);
    }
    let credentials = credentials();
    let token = credentials["accessToken"].as_str().unwrap_or("");
    if token.is_empty() {
        return Err(AppError::msg(
            "Brak zalogowanego konta claude.ai w Claude Code (zaloguj sie w claude).",
        ));
    }
    let expires_at = num(&credentials, "expiresAt") / 1000.0;
    if expires_at > 0.0 && expires_at < now() {
        return Err(AppError::msg(
            "Token Claude Code wygasl - odswiezy sie przy najblizszym uzyciu claude.",
        ));
    }
    let response = crate::runtime::http(HTTP_TIMEOUT_SECONDS)?
        .get(USAGE_URL)
        .bearer_auth(token)
        .header("anthropic-beta", "oauth-2025-04-20")
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| AppError::msg(format!("brak polaczenia ({e}).")))?;
    let status = response.status().as_u16();
    if status == TOO_MANY_REQUESTS {
        let mut cache = cache;
        cache["retry_at"] = json!(now() + USAGE_BACKOFF);
        let _ = write_json(&cache_file, &cache);
        return cached
            .filter(|windows| !windows.is_empty())
            .ok_or_else(|| AppError::msg("serwer chwilowo nie odpowiada (za duzo zapytan), sprobuje za kilka minut."));
    }
    if !response.status().is_success() {
        return Err(AppError::msg(format!("HTTP {status} z api.anthropic.com.")));
    }
    let raw = response.json::<Value>().await?;
    let windows = parse_usage(&raw);
    // the answer as it came (no token in it): plans differ in what they carry
    let _ = write_json(&paths.state_file("claude_usage_raw.json"), &raw);
    let _ = write_json(&cache_file, &json!({ "at": now(), "windows": windows }));
    Ok(windows)
}

/// The usage cached on disk (the window shows it while a new reading is on its way).
pub fn cached_usage(paths: &Paths) -> Vec<UsageWindow> {
    read_json::<Value>(&paths.state_file("claude_usage.json"), Value::Null)
        .get("windows")
        .and_then(|w| serde_json::from_value(w.clone()).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_and_usage() {
        assert_eq!(plan_name("max", "default_claude_max_5x"), "Max 5x");
        assert_eq!(plan_name("pro", ""), "Pro");
        let windows = parse_usage(
            &json!({"seven_day": {"utilization": 12.0}, "five_hour": {"utilization": 40.5, "resets_at": "x"}, "other": 1}),
        );
        assert_eq!(
            windows.iter().map(|x| x.key.as_str()).collect::<Vec<_>>(),
            ["five_hour", "seven_day"]
        );
    }
}
