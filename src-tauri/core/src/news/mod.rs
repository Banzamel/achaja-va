//! News from work tools: Jira (my issues that changed, new ones, deadlines) and Slack (direct
//! messages, mentions, chosen channels), each read through its claude.ai connector by a small
//! read-only `claude -p` (connectors/run.rs). What deserves it becomes a note in the
//! conversation and a desktop notification, and - when the user wants - a spoken message here
//! and a push to the phone. Replying and changing things is the voice session's job (skills
//! `slack`, `jira`), always behind the gate. A separate process (`Achaja.exe news run`).

mod alert;
mod both;
mod check;
mod deliver;
mod jira;
pub mod morning;
pub mod overview;
mod rounds;
mod slack;
mod toast;
mod today;

use clap::Subcommand;

use crate::config::Config;
use crate::error::Result;
use crate::paths::Paths;

pub use check::run_loop;

#[derive(Debug, Subcommand)]
pub enum NewsCmd {
    /// Ustawienia, konektory, ostatnie sprawdzenie i ostatnie nowosci
    Status,
    /// Jedno sprawdzenie teraz (Jira i Slack)
    Once,
    /// Petla w tle (uruchamia ja Achaja)
    Run,
    /// Co juz wiadomo dzis: poranny przeglad i nowosci od niego (zanim zapytasz Jire lub Slacka)
    Today,
    /// Godzina porannego przegladu: HH:MM albo off
    Morning { at: String },
    /// Wazne kanaly Slacka: list | add <kanal> | remove <kanal>
    Channels { action: String, name: Option<String> },
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub enabled: bool,
    pub jira: bool,
    pub jira_every: f64,
    pub slack: bool,
    pub slack_every: f64,
    pub slack_dm: bool,
    pub slack_mentions: bool,
    pub channels: Vec<String>,
    pub voice: bool,
    pub phone: bool,
    pub voice_hours: String,
    pub work_hours: String,
    pub work_days_only: bool,
    pub model: String,
}

pub fn settings(cfg: &Config) -> Settings {
    let f = crate::settings::news_form::load(cfg);
    Settings {
        enabled: f.enabled,
        jira: f.jira,
        jira_every: f.jira_minutes.clamp(5.0, 240.0) * 60.0,
        slack: f.slack,
        slack_every: f.slack_minutes.clamp(2.0, 120.0) * 60.0,
        slack_dm: f.slack_dm,
        slack_mentions: f.slack_mentions,
        channels: cfg.strs("news.slack_channels"),
        voice: f.voice,
        phone: f.phone,
        voice_hours: f.voice_hours,
        work_hours: f.work_hours,
        work_days_only: f.work_days_only,
        model: cfg.str_or("news.model", "haiku"),
    }
}

fn channels_cmd(paths: &Paths, action: &str, name: Option<String>) -> Result<()> {
    let mut raw = crate::config::load_raw(paths)?;
    let mut list = Config::new(raw.clone()).strs("news.slack_channels");
    let name = name
        .map(|n| crate::settings::news_form::channels(&n))
        .unwrap_or_default();
    match action {
        "add" => list.extend(name.into_iter().filter(|n| !list.contains(n)).collect::<Vec<_>>()),
        "remove" => list.retain(|c| !name.contains(c)),
        "list" => {}
        _ => {
            return Err(crate::error::AppError::msg(
                "Uzyj: achaja news channels list | add <kanal> | remove <kanal>",
            ))
        }
    }
    if action != "list" {
        raw["news"]["slack_channels"] = serde_json::json!(list);
        crate::config::save_raw(paths, &raw)?;
    }
    println!(
        "Wazne kanaly Slacka: {}",
        if list.is_empty() {
            "(brak)".to_string()
        } else {
            list.iter().map(|c| format!("#{c}")).collect::<Vec<_>>().join(", ")
        }
    );
    Ok(())
}

pub fn cli(paths: &Paths, cmd: NewsCmd) -> Result<i32> {
    match cmd {
        NewsCmd::Status => check::print_status(paths),
        NewsCmd::Once => {
            let cfg = crate::config::load(paths)?;
            crate::runtime::block_on(async { Ok(check::round(paths, &cfg, true).await) })?;
            check::print_status(paths);
        }
        NewsCmd::Run => return Ok(run_loop(paths)),
        NewsCmd::Channels { action, name } => channels_cmd(paths, &action, name)?,
        NewsCmd::Today => today::print(paths),
        NewsCmd::Morning { at } => morning::set(paths, &at)?,
    }
    Ok(0)
}
