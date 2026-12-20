//! Quitting closes everything: the Claude session, the mail watcher, phone alerts, speech,
//! project agents and background jobs, with their children. A number from a state file may be
//! stale (after a restart it belongs to another program), so only Achaja's kind of process is
//! stopped.

use std::sync::atomic::Ordering;

use achaja_core::json::{read_text, read_value};
use achaja_core::paths::Paths;
use achaja_core::process::{kill_tree, pid_alive, process_name};

use super::state::AppState;

/// The programs Achaja starts; a stale PID of anything else is left alone.
const OUR_PROGRAMS: [&str; 4] = ["achaja.exe", "claude.exe", "cmd.exe", "node.exe"];

fn background_pids(paths: &Paths) -> Vec<u32> {
    let mut pids: Vec<u32> = [
        read_value(&paths.state().join("mail").join("status.json"))["pid"].as_u64(),
        read_value(&paths.state().join("phone").join("run.json"))["pid"].as_u64(),
        read_value(&paths.state().join("bridge-run.json"))["pid"].as_u64(),
    ]
    .into_iter()
    .flatten()
    .map(|x| x as u32)
    .collect();
    if let Some(agents) = read_value(&paths.agents().join("running.json")).as_object() {
        pids.extend(
            agents
                .values()
                .filter_map(|agent| agent["pid"].as_u64())
                .map(|x| x as u32),
        );
    }
    let mut files = vec![paths.state_file("tts.pid")];
    files.extend(
        std::fs::read_dir(paths.state().join("jobs"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|file| file.extension().is_some_and(|ext| ext == "pid")),
    );
    pids.extend(
        files
            .iter()
            .filter_map(|file| read_text(file).and_then(|text| text.trim().parse::<u32>().ok())),
    );
    pids
}

fn ours(pid: u32) -> bool {
    process_name(pid).is_some_and(|name| OUR_PROGRAMS.contains(&name.as_str()))
}

pub fn stop_everything(app_state: &AppState) {
    app_state.quitting.store(true, Ordering::Relaxed);
    let session = app_state.claude_pid();
    super::listener::stop(app_state);
    let me = std::process::id();
    for pid in background_pids(&app_state.paths).into_iter().chain(session) {
        if pid != me && pid_alive(pid) && ours(pid) {
            kill_tree(pid);
        }
    }
}
