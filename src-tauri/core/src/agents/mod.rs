//! Agents: Claude started in a project's folder with that project's own rules, its progress in
//! the Agents tab and its report back to Achaja (`achaja agent ...`). Every conversation of an
//! agent is remembered (history.rs), so the user can go back to one or talk to the agent directly
//! in a terminal (console.rs).

pub mod args;
pub mod console;
pub mod history;
pub mod resolve;
pub mod run;
pub mod stream;

use std::path::Path;

use clap::Subcommand;
use serde_json::{json, Map, Value};

use crate::config;
use crate::error::{AppError, Result};
use crate::json::{mtime, now, read_json, write_json};
use crate::paths::Paths;
use crate::process::{kill_tree, pid_alive};

pub const AGENT_PROMPT: &str = "Pracujesz jako agent projektu \"{name}\" na zlecenie Achai - glosowego koordynatora uzytkownika. Uzytkownik jest z dala od komputera i NIE odpowie na pytania w trakcie Twojej pracy.\n- Wykonaj zadanie samodzielnie, zgodnie z zasadami tego projektu (jego CLAUDE.md, skille, ustawienia).\n- Akcji ryzykownych (git push, deploy, produkcja, usuwanie danych, migracje na bazie, wydatki) NIE wykonuj - opisz je jako propozycje w podsumowaniu.\n- Gdy brakuje decyzji, wybierz rozsadne domyslne rozwiazanie, jesli jest odwracalne; w przeciwnym razie zapytaj w podsumowaniu.\n- Zakoncz odpowiedz sekcja \"PODSUMOWANIE\" po polsku: co zrobiono, zmienione pliki, wyniki testow/buildow, problemy, oraz \"PYTANIA\" do uzytkownika (jesli sa).";

const STATUS_PROMPT_CHARS: usize = 120;
const LAST_RESULTS: usize = 5;

pub fn read_map(path: &Path) -> Map<String, Value> {
    read_json::<Value>(path, Value::Null)
        .as_object()
        .cloned()
        .unwrap_or_default()
}

pub fn write_map(path: &Path, map: &Map<String, Value>) {
    let _ = write_json(path, map);
}

/// A path in a Claude Code permission rule: C:\x\y -> //c/x/y.
pub fn rule_path(path: &Path) -> String {
    let posix = path.to_string_lossy().replace('\\', "/");
    let bytes = posix.as_bytes();
    let has_drive = bytes.len() > 2 && bytes[1] == b':' && bytes[2] == b'/';
    let posix = if has_drive {
        format!("/{}{}", posix[..1].to_lowercase(), &posix[2..])
    } else {
        posix
    };
    if posix.starts_with('/') {
        format!("/{posix}")
    } else {
        posix
    }
}

/// Agents work in other folders but neither read nor change Achaja's files: tokens and logs,
/// the hooks settings and the configuration (a way around the gate or to take the token).
pub fn protected_settings(paths: &Paths) -> String {
    let data = &paths.data;
    let targets = [
        data.join("state").join("**"),
        data.join("config.json"),
        data.join(".mcp.json"),
        data.join(".claude").join("settings.json"),
        data.join(".claude").join("settings.local.json"),
    ];
    let deny: Vec<String> = targets
        .iter()
        .flat_map(|target| {
            let rule = rule_path(target);
            [
                format!("Read({rule})"),
                format!("Edit({rule})"),
                format!("Write({rule})"),
            ]
        })
        .collect();
    json!({"permissions": {"deny": deny}}).to_string()
}

#[derive(Debug, Subcommand)]
pub enum AgentCmd {
    /// Projekty i aliasy
    List,
    /// Kto pracuje, ostatnie wyniki
    Status,
    /// Zleca zadanie (czeka na wynik)
    Run {
        project: String,
        #[arg(long)]
        prompt: Option<String>,
        #[arg(long)]
        prompt_file: Option<String>,
        #[arg(long)]
        new: bool,
        /// Wraca do wskazanej rozmowy agenta: id albo numer z `agent sessions`
        #[arg(long)]
        session: Option<String>,
    },
    /// Rozmowy agenta, od najnowszej
    Sessions { project: String },
    /// Pelny ostatni wynik agenta
    Last { project: String },
    /// Przerywa prace agenta
    Stop { project: String },
}

/// Agents now working: name -> (pid, started, prompt).
pub fn running(paths: &Paths) -> Map<String, Value> {
    let mut map = read_map(&paths.agents().join("running.json"));
    map.retain(|_, agent| agent["pid"].as_u64().is_some_and(|pid| pid_alive(pid as u32)));
    map
}

pub fn stop(paths: &Paths, name: &str) -> bool {
    match running(paths).get(name).and_then(|agent| agent["pid"].as_u64()) {
        Some(pid) => {
            kill_tree(pid as u32);
            true
        }
        None => false,
    }
}

fn print_list(paths: &Paths, config: &config::Config) {
    let projects = resolve::all_projects(config);
    if projects.is_empty() {
        let roots = config.strs("agents.project_roots").join(", ");
        println!(
            "Brak projektow. Ustaw agents.project_roots w config.json (teraz: {}).",
            if roots.is_empty() { "(brak)" } else { &roots }
        );
    }
    let sessions = read_map(&paths.agents().join("sessions.json"));
    let aliases = resolve::aliases(config);
    for (name, path) in projects {
        let own: Vec<&str> = aliases
            .iter()
            .filter(|(_, target)| **target == name)
            .map(|(alias, _)| alias.as_str())
            .collect();
        let own = if own.is_empty() {
            "-".to_string()
        } else {
            own.join(", ")
        };
        let has_rules = path.join(".claude").is_dir() || path.join("CLAUDE.md").exists();
        println!(
            "{name:25} aliasy: {own:25} .claude: {:4} rozmowa: {}",
            if has_rules { "tak" } else { "nie" },
            if sessions.contains_key(&name) { "tak" } else { "nie" }
        );
    }
}

fn print_status(paths: &Paths) {
    let alive = running(paths);
    if alive.is_empty() {
        println!("Zaden agent teraz nie pracuje.");
    }
    for (name, agent) in &alive {
        let minutes = ((now() - agent["started"].as_f64().unwrap_or(now())) / 60.0).round();
        println!(
            "PRACUJE: {name} od {minutes} min - {}",
            crate::text::truncate_chars(agent["prompt"].as_str().unwrap_or(""), STATUS_PROMPT_CHARS)
        );
    }
    let mut lasts: Vec<_> = std::fs::read_dir(paths.agents())
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.to_string_lossy().ends_with("-last.md"))
        .collect();
    lasts.sort_by(|a, b| mtime(b).total_cmp(&mtime(a)));
    for file in lasts.iter().take(LAST_RESULTS) {
        let name = file
            .file_name()
            .map(|file_name| file_name.to_string_lossy().trim_end_matches("-last.md").to_string())
            .unwrap_or_default();
        let when = crate::plan::schedule::from_ts(mtime(file)).format("%H:%M %d.%m");
        println!("Ostatni wynik: {name} ({when})");
    }
}

fn print_sessions(paths: &Paths, name: &str) {
    let list = history::load(paths, name);
    if list.is_empty() {
        println!("Agent {name} nie ma jeszcze zapisanych rozmow.");
    }
    for (i, conversation) in list.iter().enumerate() {
        let when = crate::plan::schedule::from_ts(conversation.last).format("%H:%M %d.%m");
        println!(
            "{}. {when} ({} zlecen) {} | ostatnio: {} | id {}",
            i + 1,
            conversation.runs,
            conversation.first,
            conversation.latest,
            conversation.id
        );
    }
}

pub fn cli(paths: &Paths, cmd: AgentCmd) -> Result<i32> {
    let config = config::load(paths)?;
    match cmd {
        AgentCmd::List => print_list(paths, &config),
        AgentCmd::Status => print_status(paths),
        AgentCmd::Run {
            project,
            prompt,
            prompt_file,
            new,
            session,
        } => {
            let (name, folder) = resolve::resolve(&project, &config)?;
            let session = match session {
                Some(wanted) => Some(history::find(paths, &name, &wanted).ok_or_else(|| {
                    AppError::msg(format!(
                        "Agent {name} nie ma rozmowy {wanted} (zobacz: achaja agent sessions {name})."
                    ))
                })?),
                None => None,
            };
            let text = match (prompt_file, prompt) {
                (Some(file), _) => std::fs::read_to_string(file)?,
                (None, Some(prompt)) => prompt,
                _ => String::new(),
            };
            if text.trim().is_empty() {
                return Err(AppError::msg("Brak tresci zlecenia (--prompt lub --prompt-file)."));
            }
            let start = run::Start {
                name: &name,
                folder: &folder,
                prompt: &text,
                new,
                session: session.as_deref(),
            };
            return run::run(paths, &config, &start);
        }
        AgentCmd::Sessions { project } => {
            let (name, _) = resolve::resolve(&project, &config)?;
            print_sessions(paths, &name);
        }
        AgentCmd::Last { project } => {
            let (name, _) = resolve::resolve(&project, &config)?;
            let file = paths.agents().join(format!("{name}-last.md"));
            println!(
                "{}",
                crate::json::read_text(&file).unwrap_or_else(|| format!("Brak wynikow dla {name}."))
            );
        }
        AgentCmd::Stop { project } => {
            let (name, _) = resolve::resolve(&project, &config)?;
            println!(
                "{}",
                if stop(paths, &name) {
                    format!("Przerwano agenta {name}.")
                } else {
                    format!("Agent {name} nie pracuje.")
                }
            );
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_paths_are_posix() {
        assert_eq!(
            rule_path(Path::new(r"C:\Banzamel\Achaja\data\state\**")),
            "//c/Banzamel/Achaja/data/state/**"
        );
    }
}
