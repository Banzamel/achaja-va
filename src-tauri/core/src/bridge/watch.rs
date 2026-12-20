//! `Achaja.exe bridge run`, started by the window when the bridge is on: every few seconds a
//! heartbeat in the shared folder and a look for unread posts; each one is read by the model
//! (process.rs), then marked read. Only listing a folder costs nothing, so the model runs only
//! when something new is there. One watcher per data folder; it ends when the bridge is off.

use super::folder::Folder;
use super::status::{self, Status};
use super::{inbox, process, Settings};
use crate::json::{now, write_json};
use crate::paths::Paths;
use crate::process::single_instance;

pub fn run_loop(paths: &Paths) -> i32 {
    if !single_instance("AchajaBridge") {
        return 0;
    }
    let _ = write_json(
        &paths.state().join("bridge-run.json"),
        &serde_json::json!({"pid": std::process::id()}),
    );
    loop {
        let config = crate::config::load_or_default(paths);
        let settings = super::settings(&config);
        if !settings.enabled {
            let mut status = status::read(paths);
            status.enabled = false;
            status.reading = false;
            status::write(paths, &status);
            return 0;
        }
        tick(paths, &config, &settings);
        std::thread::sleep(settings.poll);
    }
}

/// One look at the folder: heartbeat, the unread posts read one by one, the status kept current.
pub fn tick(paths: &Paths, config: &crate::config::Config, settings: &Settings) {
    let mut status = Status {
        enabled: true,
        name: settings.name.clone(),
        ..status::read(paths)
    };
    let folder = Folder::new(&settings.folder);
    if let Err(error) = folder
        .check()
        .and_then(|_| folder.heartbeat(&settings.name, crate::VERSION))
    {
        status.error = error.to_string();
        status.reading = false;
        status::write(paths, &status);
        return;
    }
    status.error.clear();
    status.members = status::present(&folder.members(), &settings.name, now());
    let unread = inbox::unread(
        &folder.posts(),
        &settings.name,
        &folder.receipts(&settings.name),
        &settings.allow,
    );
    status.unread = unread.len();
    if !unread.is_empty() {
        status.last_change_at = now();
    }
    status::write(paths, &status);
    for post in unread {
        status.reading = true;
        status.reading_from = post.from.clone();
        status::write(paths, &status);
        let outcome = process::read_post(paths, config, settings, &post);
        if !outcome.note.is_empty() {
            process::tell(paths, &post.from, &outcome.note);
        }
        // a failed read is marked too: a post the model cannot handle must not cost tokens every
        // few seconds forever; the user gets a note instead
        if !outcome.ok {
            process::tell(
                paths,
                &post.from,
                "nie udało się przeczytać wiadomości z mostu (szczegóły: achaja bridge inbox).",
            );
        }
        let _ = folder.mark_read(&settings.name, std::slice::from_ref(&post.id));
        status.unread = status.unread.saturating_sub(1);
        status.last_read_at = now();
    }
    status.reading = false;
    status.reading_from.clear();
    status::write(paths, &status);
}
