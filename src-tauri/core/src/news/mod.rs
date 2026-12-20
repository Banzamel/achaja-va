//! News from work tools: Jira (my issues that changed, new ones, deadlines) and Slack (direct
//! messages, mentions, chosen channels), each read through its claude.ai connector by a small
//! read-only `claude -p` (connectors/run.rs). What deserves it becomes a note in the
//! conversation and a desktop notification, and - when the user wants - a spoken message here
//! and a push to the phone. Replying and changing things is the voice session's job (skills
//! `slack`, `jira`), always behind the gate. A separate process (`Achaja.exe news run`).

mod alert;
pub mod board;
mod both;
mod check;
mod deliver;
mod dossier;
mod jira;
mod mentions;
pub mod morning;
pub mod overview;
mod progress;
mod rounds;
mod slack;
pub mod toast;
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
    /// Odczytaj teraz tablice Jiry i baze wiedzy zadan (w tle, postep w sekcji Zadania)
    Sync,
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
    /// How often the Tasks board reads Jira (seconds).
    pub board_every: f64,
    /// Keep the knowledge base of my issues (comments, files, Slack, a summary).
    pub dossiers: bool,
    /// How often Slack is searched for each of my open issues (seconds).
    pub dossier_slack_every: f64,
    pub slack: bool,
    pub slack_every: f64,
    /// Slack every minute; Jira then never rides along on a Slack check (it would run far too often).
    pub slack_live: bool,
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

pub fn settings(config: &Config) -> Settings {
    let form = crate::settings::news_form::load(config);
    Settings {
        enabled: form.enabled,
        jira: form.jira,
        jira_every: form.jira_minutes.clamp(5.0, 240.0) * 60.0,
        board_every: config.f64_or("news.board_minutes", 10.0).clamp(5.0, 240.0) * 60.0,
        dossiers: form.dossiers,
        dossier_slack_every: config.f64_or("news.dossier_slack_hours", 24.0).clamp(1.0, 168.0) * 3600.0,
        slack: form.slack,
        slack_every: slack_every(&form),
        slack_live: form.slack_live,
        slack_dm: form.slack_dm,
        slack_mentions: form.slack_mentions,
        channels: config.strs("news.slack_channels"),
        voice: form.voice,
        phone: form.phone,
        voice_hours: form.voice_hours,
        work_hours: form.work_hours,
        work_days_only: form.work_days_only,
        model: config.str_or("news.model", "haiku"),
    }
}

/// The news loop ticks once a minute, so "live" means every tick.
const LIVE_EVERY_SECS: f64 = 60.0;

/// Seconds between Slack checks: one loop tick when live, else news.slack_minutes.
fn slack_every(form: &crate::settings::news_form::NewsForm) -> f64 {
    if form.slack_live {
        return LIVE_EVERY_SECS;
    }
    form.slack_minutes.clamp(2.0, 120.0) * 60.0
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
            let config = crate::config::load(paths)?;
            crate::runtime::block_on(async { Ok(check::round(paths, &config, true).await) })?;
            crate::state::stamp(paths, board::REFRESH);
            board::run(paths, &config);
            check::print_status(paths);
        }
        NewsCmd::Run => return Ok(run_loop(paths)),
        NewsCmd::Channels { action, name } => channels_cmd(paths, &action, name)?,
        NewsCmd::Sync => {
            crate::state::stamp(paths, board::REFRESH);
            println!("Synchronizacja zadan ruszy w ciagu minuty (gdy okno Achai jest wlaczone).");
        }
        NewsCmd::Today => today::print(paths),
        NewsCmd::Morning { at } => morning::set(paths, &at)?,
    }
    Ok(0)
}
