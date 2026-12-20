//! `achaja agent run <project>`: Claude in the project's folder (with the project's own
//! .claude, CLAUDE.md and skills), its progress in state\agents\<project>.log (the Agents tab),
//! and the report printed at the end for Achaja to summarize. Successive orders to the same
//! project continue its conversation (--resume) unless --new. An agent without any progress for
//! agents.hang_minutes is stopped; agents.max_budget_usd caps one run at API prices, and the
//! run's tokens go to the ledger (the Claude tab's statistics).

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Map, Value};

use super::stream::{parse_line, report, Event};
use super::{protected_settings, read_map, write_map, AGENT_PROMPT};
use crate::config::Config;
use crate::error::{AppError, Result};
use crate::json::{now, write_text};
use crate::paths::Paths;
use crate::process::{claude_command, find_claude, kill_tree, pid_alive};

const HANG_CHECK: Duration = Duration::from_secs(15);
/// The order as shown in the Agents tab and `achaja agent status`.
const PROMPT_CHARS: usize = 300;

struct Log(std::fs::File);

impl Log {
    fn line(&mut self, text: &str) {
        let _ = writeln!(self.0, "{text}");
        let _ = self.0.flush();
    }
}

/// claude -p with the agent's rules, reach and budget; `session` continues that conversation.
fn command(paths: &Paths, config: &Config, claude: &Path, name: &str, session: Option<&str>) -> Command {
    let mut command = claude_command(claude);
    command.args([
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--permission-mode",
        &config.str_or("agents.permission_mode", "auto"),
    ]);
    command.args([
        "--append-system-prompt",
        &AGENT_PROMPT.replace("{name}", name),
        "--settings",
        &protected_settings(paths),
    ]);
    command
        .args(super::args::reach_args(config, name))
        .envs(super::args::ENV.iter().copied());
    // a spending limit at API prices (0 = none: a coding agent may need a long run)
    let budget = config.f64_or("agents.max_budget_usd", 0.0);
    if budget > 0.0 {
        command.args(["--max-budget-usd", &format!("{budget}")]);
    }
    if let Some(id) = session {
        command.args(["--resume", id]);
    }
    command
}

fn open_log(path: &Path, name: &str, folder: &Path, prompt: &str, resumed: bool) -> Result<Log> {
    let mut log = Log(std::fs::File::create(path)?);
    log.line(&format!("=== Agent {name} ({}) ===", folder.display()));
    let mode = if resumed { "kontynuacja rozmowy" } else { "nowa rozmowa" };
    log.line(&format!(
        "Start: {}  |  {mode}",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
    ));
    log.line(&format!("Zlecenie: {prompt}\n"));
    Ok(log)
}

/// A hung agent (a tool that never returns) ends itself after `hang` seconds without progress;
/// the flag tells afterwards that it was stopped this way.
fn watch_hang(pid: u32, hang: f64, last: Arc<AtomicU64>) -> Arc<AtomicBool> {
    let hung = Arc::new(AtomicBool::new(false));
    let flag = hung.clone();
    std::thread::spawn(move || {
        while pid_alive(pid) {
            std::thread::sleep(HANG_CHECK);
            let quiet_for = now() - last.load(Ordering::Relaxed) as f64;
            if hang > 0.0 && pid_alive(pid) && quiet_for > hang {
                flag.store(true, Ordering::Relaxed);
                kill_tree(pid);
                return;
            }
        }
    });
    hung
}

/// The lines of a child's output pipe (none when it was not captured).
fn lines_of(pipe: Option<impl std::io::Read>) -> impl Iterator<Item = String> {
    pipe.map(|pipe| BufReader::new(pipe).lines().map_while(std::result::Result::ok))
        .into_iter()
        .flatten()
}

/// The agent's conversation id, kept to resume it next time.
fn remember_session(dir: &Path, sessions: &mut Map<String, Value>, name: &str, id: &str) {
    sessions.insert(name.to_string(), json!(id));
    write_map(&dir.join("sessions.json"), sessions);
}

fn without_result(name: &str, dir: &Path, log_path: &Path, hang: f64, hung: bool, code: i32) -> String {
    if !hung {
        return format!(
            "Agent {name} zakonczyl sie bez wyniku (kod {code}). Log: {}",
            log_path.display()
        );
    }
    let text = format!(
        "Agent {name} zawiesil sie - przez {} min nie bylo postepu, wiec go przerwalam. Ostatnie kroki sa w logu: {}",
        (hang / 60.0).round(),
        log_path.display()
    );
    let _ = write_text(
        &dir.join(format!("{name}-last.md")),
        &format!("# Wynik agenta {name}\n\n{text}\n"),
    );
    text
}

/// One order for an agent: which project, what to do and which conversation it continues.
pub struct Start<'a> {
    pub name: &'a str,
    pub folder: &'a Path,
    pub prompt: &'a str,
    /// A new conversation instead of the last one.
    pub new: bool,
    /// This conversation instead of the last one (wins over `new`).
    pub session: Option<&'a str>,
}

pub fn run(paths: &Paths, config: &Config, start: &Start) -> Result<i32> {
    let Start {
        name, folder, prompt, ..
    } = *start;
    let dir = paths.agents();
    let mut running = read_map(&dir.join("running.json"));
    let busy = running
        .get(name)
        .and_then(|entry| entry["pid"].as_u64())
        .filter(|pid| pid_alive(*pid as u32));
    if let Some(pid) = busy {
        return Err(AppError::msg(format!(
            "Agent {name} juz pracuje (PID {pid}). Poczekaj na wynik albo uzyj: achaja.cmd agent stop {name}"
        )));
    }
    let claude = find_claude().ok_or_else(|| AppError::msg("Nie znaleziono 'claude' w PATH."))?;
    let mut sessions = read_map(&dir.join("sessions.json"));
    let last = sessions.get(name).and_then(Value::as_str).filter(|_| !start.new);
    let previous = start.session.or(last);
    let resumed = previous.is_some();
    let mut command = command(paths, config, &claude, name, previous);
    let log_path = dir.join(format!("{name}.log"));
    let mut log = open_log(&log_path, name, folder, prompt, resumed)?;
    command
        .current_dir(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let pid = child.id();
    running.insert(
        name.to_string(),
        json!({"pid": pid, "started": now(), "prompt": crate::text::truncate_chars(prompt, PROMPT_CHARS)}),
    );
    write_map(&dir.join("running.json"), &running);
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(prompt.as_bytes())?;
    }
    let hang = config.f64_or("agents.hang_minutes", 45.0) * 60.0;
    let last = Arc::new(AtomicU64::new(now() as u64));
    let hung = watch_hang(pid, hang, last.clone());
    let stderr = child.stderr.take();
    let mut result: Option<Value> = None;
    for line in lines_of(child.stdout.take()) {
        last.store(now() as u64, Ordering::Relaxed);
        for event in parse_line(&line) {
            match event {
                Event::Session(id) => remember_session(&dir, &mut sessions, name, &id),
                Event::Log(text) => log.line(&text),
                Event::Result(value) => result = Some(value),
                Event::Nothing => {}
            }
        }
    }
    let status = child.wait()?;
    for line in lines_of(stderr).filter(|line| !line.trim().is_empty()) {
        log.line(&format!("  {line}"));
    }
    let mut running = read_map(&dir.join("running.json"));
    running.remove(name);
    write_map(&dir.join("running.json"), &running);
    let Some(result) = result else {
        let code = status.code().unwrap_or(-1);
        let text = without_result(name, &dir, &log_path, hang, hung.load(Ordering::Relaxed), code);
        log.line(&text);
        log.line("=== KONIEC ===");
        println!("{text}");
        return Ok(1);
    };
    if let Some(id) = result["session_id"].as_str() {
        remember_session(&dir, &mut sessions, name, id);
        super::history::note(paths, name, id, prompt);
    }
    crate::tokens::ledger::append(
        paths,
        &crate::tokens::ledger::Entry::from_result("agent", name, &result, ""),
    );
    let text = report(name, &result);
    write_text(&dir.join(format!("{name}-last.md")), &text)?;
    log.line(&format!("\n{text}"));
    log.line("=== KONIEC ===");
    println!("{text}");
    Ok(0)
}
