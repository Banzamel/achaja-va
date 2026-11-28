//! The background mail watcher (`Achaja.exe mail watch`, started by the window when mail is on):
//! IMAP IDLE on every account, rules and the model sort new mail, ads, spam and threats leave the
//! inbox on the server, and a spoken report comes when Achaja is not talking to the user. One
//! instance per computer. Log: state\mail\watch.log, results: state\mail\messages.json.

pub mod announce;
pub mod classify;
mod handle;
mod purge;
mod rules;
mod session;

use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::config::{self, Config};
use crate::json::{append_line, now, read_json, write_json};
use crate::paths::Paths;
use crate::process::single_instance;

/// Size at which watch.log is rotated to watch.log.1.
const LOG_ROTATE_BYTES: u64 = 1_000_000;

#[derive(Default)]
pub struct Pending {
    pub report: bool,
    pub texts: Vec<String>,
}

pub struct Ctx {
    pub paths: Paths,
    pub config: Config,
    pub pending: Mutex<Pending>,
    status_lock: Mutex<()>,
}

impl Ctx {
    pub fn log(&self, message: &str) {
        let file = self.paths.state().join("mail").join("watch.log");
        let full = std::fs::metadata(&file).is_ok_and(|x| x.len() > LOG_ROTATE_BYTES);
        if full {
            let _ = std::fs::rename(&file, file.with_extension("log.1"));
        }
        let _ = append_line(
            &file,
            &format!("{} {message}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")),
        );
    }

    pub fn set_status(&self, account: &str, fields: Value) {
        let _guard = self.status_lock.lock();
        let file = self.paths.state().join("mail").join("status.json");
        let mut status: Value = read_json(&file, json!({}));
        if !status["accounts"].is_object() {
            status["accounts"] = json!({});
        }
        if !status["accounts"][account].is_object() {
            status["accounts"][account] = json!({});
        }
        if let (Some(target), Some(changes)) = (status["accounts"][account].as_object_mut(), fields.as_object()) {
            for (key, value) in changes {
                target.insert(key.clone(), value.clone());
            }
        }
        let _ = write_json(&file, &status);
    }

    pub fn queue_text(&self, text: String) {
        if let Ok(mut pending) = self.pending.lock() {
            pending.texts.push(text);
        }
    }

    pub fn lang(&self) -> &'static str {
        crate::mail::accounts::lang(&self.config)
    }
}

/// The watcher process; returns its exit code.
pub fn main(paths: &Paths) -> i32 {
    if !single_instance("AchajaMail") {
        return 0;
    }
    let config = config::load_or_default(paths);
    let ctx = Arc::new(Ctx {
        paths: paths.clone(),
        config: config.clone(),
        pending: Mutex::new(Pending::default()),
        status_lock: Mutex::new(()),
    });
    let accounts = crate::mail::accounts::accounts(&config, false);
    if !config.bool_or("mail.enabled", false) || accounts.is_empty() {
        ctx.log("Poczta wylaczona (mail.enabled) albo brak kont - koncze.");
        return 0;
    }
    let _ = write_json(
        &paths.state().join("mail").join("status.json"),
        &json!({"pid": std::process::id(), "started": now(), "accounts": {}}),
    );
    ctx.log(&format!(
        "Start nasluchu poczty: {}",
        accounts.iter().map(|x| x.name.as_str()).collect::<Vec<_>>().join(", ")
    ));
    let Ok(runtime) = crate::runtime::multi_thread() else {
        return 1;
    };
    runtime.block_on(async {
        for account in accounts.clone() {
            if account.text("password").is_empty() {
                ctx.log(&format!("[{}] brak hasla w config.json - pomijam", account.name));
                ctx.set_status(
                    &account.name,
                    json!({"state": "error", "error": "brak hasla w config.json"}),
                );
                continue;
            }
            tokio::spawn(session::watch_account(ctx.clone(), account));
        }
        announce::run(ctx.clone(), accounts.len() > 1).await;
    });
    0
}
