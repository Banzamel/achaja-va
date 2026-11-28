//! One account's connection: on the first start (or a rebuilt mailbox) the existing mail is
//! queued for review (all unread plus the last scan_existing_days days); then new mail is
//! handled as it comes (IDLE, or polling), old mail in batches between, and Achaja's folders are
//! purged delete_after_days after the move. Errors reconnect with a growing pause; a refused
//! login is said aloud once and retried every 30 minutes.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use super::handle::handle;
use super::Ctx;
use crate::error::Result;
use crate::json::{now, read_json, write_json};
use crate::mail::accounts::{Account, DEFAULT_POLL_SECS};
use crate::mail::imap::{connect, imap_date, Imap};

const IDLE_RENEW: Duration = Duration::from_secs(600);
const BATCH: usize = 10;
const BACKLOG_BATCH: usize = 20;
/// Reconnect pauses: the first, the longest, and the one after a refused login.
const FIRST_BACKOFF_SECS: u64 = 30;
const MAX_BACKOFF_SECS: u64 = 600;
const AUTH_RETRY_SECS: u64 = 1800;
const PURGE_EVERY_SECS: f64 = 6.0 * 3600.0;
const DEFAULT_SCAN_DAYS: f64 = 30.0;
const STATUS_ERROR_CHARS: usize = 300;

pub async fn watch_account(ctx: Arc<Ctx>, account: Account) {
    let mut backoff = FIRST_BACKOFF_SECS;
    let mut spoken_auth = false;
    loop {
        let Err(e) = run(&ctx, &account, &mut spoken_auth).await else {
            backoff = FIRST_BACKOFF_SECS;
            continue;
        };
        let text = e.to_string();
        ctx.log(&format!("[{}] blad: {text}", account.name));
        ctx.set_status(
            &account.name,
            json!({"state": "error", "error": crate::text::truncate_chars(&text, STATUS_ERROR_CHARS)}),
        );
        let lower = text.to_lowercase();
        let auth = lower.contains("authenticat") || lower.contains("login");
        if auth && !spoken_auth {
            spoken_auth = true;
            ctx.queue_text(login_failed(&ctx, &account));
        }
        let pause = if auth { AUTH_RETRY_SECS } else { backoff };
        tokio::time::sleep(Duration::from_secs(pause)).await;
        backoff = (backoff * 2).min(MAX_BACKOFF_SECS);
    }
}

fn login_failed(ctx: &Ctx, account: &Account) -> String {
    if ctx.lang() == "pl" {
        format!(
            "Nie mogę zalogować się do poczty {}. Sprawdź hasło w konfiguracji.",
            account.name
        )
    } else {
        format!(
            "I can't log in to the mailbox {}. Check the password in the config.",
            account.name
        )
    }
}

fn state_file(ctx: &Ctx, account: &Account) -> std::path::PathBuf {
    ctx.paths
        .state()
        .join("mail")
        .join(format!("account-{}.json", account.safe_name()))
}

fn scan_days(account: &Account) -> u64 {
    account.number("scan_existing_days", DEFAULT_SCAN_DAYS) as u64
}

async fn plan_backlog(
    ctx: &Ctx,
    account: &Account,
    imap: &mut Imap,
    state: &mut Value,
    days: Option<u64>,
    all: bool,
) -> Result<()> {
    let last = state["last_uid"].as_u64().unwrap_or(0) as u32;
    let mut uids: Vec<u32> = if all {
        imap.search("ALL").await?
    } else {
        imap.search("UNSEEN").await?
    };
    if let (false, Some(days)) = (all, days.filter(|x| *x > 0)) {
        let since = chrono::Local::now().date_naive() - chrono::Duration::days(days as i64);
        uids.extend(imap.search(&format!("SINCE {}", imap_date(since))).await?);
    }
    uids.retain(|uid| *uid <= last);
    uids.sort_unstable_by(|x, y| y.cmp(x)); // newest first
    uids.dedup();
    state["backlog_total"] = json!(uids.len());
    state["backlog_started"] = json!(now());
    if !uids.is_empty() {
        ctx.set_status(
            &account.name,
            json!({"state": "przeglada stara poczte", "backlog": uids.len()}),
        );
    }
    state["backlog"] = json!(uids);
    Ok(())
}

fn backlog(state: &Value) -> Vec<u32> {
    state["backlog"]
        .as_array()
        .map(|list| list.iter().filter_map(|x| x.as_u64().map(|uid| uid as u32)).collect())
        .unwrap_or_default()
}

/// A new or rebuilt mailbox (UIDVALIDITY changed) starts after its newest message, with the
/// existing mail queued for review when scan_existing is on.
async fn start_fresh(ctx: &Ctx, account: &Account, imap: &mut Imap, uid_validity: Option<u32>) -> Result<Value> {
    let existing = imap.search("ALL").await?;
    let newest = existing.iter().max().copied().unwrap_or(0);
    let mut state = json!({"uidvalidity": uid_validity, "last_uid": newest});
    if account.flag("scan_existing", true) {
        plan_backlog(ctx, account, imap, &mut state, Some(scan_days(account)), false).await?;
    }
    ctx.log(&format!(
        "[{}] start od UID {}, stara poczta do przegladu: {}",
        account.name,
        state["last_uid"],
        backlog(&state).len()
    ));
    Ok(state)
}

/// A rescan asked with `achaja mail rescan` (rescan.json), taken off the file.
async fn take_rescan(ctx: &Ctx, account: &Account, imap: &mut Imap, state: &mut Value) -> Result<bool> {
    let rescan_file = ctx.paths.state().join("mail").join("rescan.json");
    let mut requests: Value = read_json(&rescan_file, json!({}));
    let Some(request) = requests.as_object_mut().and_then(|x| x.remove(&account.name)) else {
        return Ok(false);
    };
    write_json(&rescan_file, &requests)?;
    let days = request["days"].as_u64().or(Some(scan_days(account)));
    let all = request["all"].as_bool().unwrap_or(false);
    plan_backlog(ctx, account, imap, state, days, all).await?;
    ctx.log(&format!(
        "[{}] przeglad na zadanie: {} wiadomosci",
        account.name,
        backlog(state).len()
    ));
    Ok(true)
}

/// New mail in batches, repeated until nothing new arrived meanwhile.
async fn handle_new(
    ctx: &Ctx,
    account: &Account,
    imap: &mut Imap,
    inbox: &str,
    state: &mut Value,
    file: &std::path::Path,
) -> Result<()> {
    loop {
        imap.session.noop().await.map_err(crate::mail::imap::err)?;
        let last = state["last_uid"].as_u64().unwrap_or(0) as u32;
        let new: Vec<u32> = imap
            .search(&format!("UID {}:*", last + 1))
            .await?
            .into_iter()
            .filter(|uid| *uid > last)
            .collect();
        if new.is_empty() {
            return Ok(());
        }
        let chunk: Vec<u32> = new.into_iter().take(BATCH).collect();
        handle(ctx, account, imap, inbox, &chunk, false).await?;
        state["last_uid"] = json!(chunk[chunk.len() - 1]);
        write_json(file, state)?;
    }
}

/// One batch of the old mail; false when there was none left.
async fn handle_backlog(
    ctx: &Ctx,
    account: &Account,
    imap: &mut Imap,
    inbox: &str,
    state: &mut Value,
    file: &std::path::Path,
) -> Result<bool> {
    let old = backlog(state);
    if old.is_empty() {
        return Ok(false);
    }
    let chunk: Vec<u32> = old.iter().take(BACKLOG_BATCH).copied().collect();
    handle(ctx, account, imap, inbox, &chunk, true).await?;
    let left: Vec<u32> = old.into_iter().skip(chunk.len()).collect();
    state["backlog"] = json!(left);
    write_json(file, state)?;
    ctx.set_status(
        &account.name,
        json!({"state": "przeglada stara poczte", "backlog": left.len(), "last_check": now()}),
    );
    if left.is_empty() {
        super::handle::backlog_report(ctx, account, state["backlog_started"].as_f64().unwrap_or(0.0));
    }
    Ok(true)
}

/// IDLE until new mail or a rescan request, or a plain pause without IDLE.
async fn wait(ctx: &Ctx, account: &Account, imap: Imap, idle: bool) -> Result<Imap> {
    if !idle {
        let poll = account.number("poll_seconds", DEFAULT_POLL_SECS);
        tokio::time::sleep(Duration::from_secs_f64(poll)).await;
        return Ok(imap);
    }
    let name = account.name.clone();
    let paths = ctx.paths.clone();
    imap.idle(IDLE_RENEW, move || {
        read_json::<Value>(&paths.state().join("mail").join("rescan.json"), json!({}))[&name].is_object()
    })
    .await
}

async fn run(ctx: &Arc<Ctx>, account: &Account, spoken_auth: &mut bool) -> Result<()> {
    let mut imap = connect(account).await?;
    *spoken_auth = false;
    let inbox = imap.server_folder(&account.folder()).await;
    let mailbox = imap.select(&inbox).await?;
    let file = state_file(ctx, account);
    let mut state: Value = read_json(&file, json!({}));
    if state["uidvalidity"].as_u64() != mailbox.uid_validity.map(u64::from) {
        state = start_fresh(ctx, account, &mut imap, mailbox.uid_validity).await?;
        write_json(&file, &state)?;
    }
    let idle = imap.has("IDLE");
    let how = if idle {
        "IDLE".into()
    } else {
        format!("odpytywanie co {} s", account.number("poll_seconds", DEFAULT_POLL_SECS))
    };
    ctx.log(&format!("[{}] polaczono ({how})", account.name));

    let mut last_purge = 0.0;
    loop {
        if take_rescan(ctx, account, &mut imap, &mut state).await? {
            write_json(&file, &state)?;
        }
        handle_new(ctx, account, &mut imap, &inbox, &mut state, &file).await?;
        if handle_backlog(ctx, account, &mut imap, &inbox, &mut state, &file).await? {
            continue;
        }
        if now() - last_purge > PURGE_EVERY_SECS {
            last_purge = now();
            super::purge::purge(ctx, account, &mut imap, &inbox).await?;
        }
        ctx.set_status(
            &account.name,
            json!({"state": "czuwa", "last_check": now(), "error": null, "backlog": 0}),
        );
        imap = wait(ctx, account, imap, idle).await?;
    }
}
