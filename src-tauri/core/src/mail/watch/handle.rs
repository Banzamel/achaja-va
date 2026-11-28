//! Sorting one batch of messages: the user's earlier decision for mail that came back, the rules,
//! then the model; moving them on the server; logging the metadata; and the report after a
//! backlog scan.

use std::collections::{BTreeMap, HashMap};

use async_imap::types::Fetch;

use super::classify::{classify, ModelVerdict};
use super::rules::verdict;
use super::Ctx;
use crate::error::Result;
use crate::json::now;
use crate::mail::accounts::Account;
use crate::mail::imap::{flags_of, Imap};
use crate::mail::log::{self, Entry, USER_FIX};
use crate::mail::parse::{parse, Mail};
use crate::mail::report::{label, report, ReportOptions};

/// Longest subject kept in the log, and the part of it written to watch.log.
const LOGGED_SUBJECT_CHARS: usize = 200;
const WATCH_LOG_SUBJECT_CHARS: usize = 80;
/// How many important senders the backlog report names.
const REPORT_NAMES: usize = 3;
const DEFAULT_LOG_DAYS: f64 = 14.0;

/// (category, reason, decided by the user)
type Decision = (String, String, bool);

/// The category the user chose for a message that is back in the inbox, or None.
fn user_decision(previous: Option<&Entry>, inbox: &str) -> Option<String> {
    let previous = previous?;
    if !previous.folder.is_empty() && previous.folder != inbox && previous.folder != "usunieta" {
        return Some("normal".into()); // it lay in another folder and the user dragged it back
    }
    (previous.user_fixed || previous.reason == USER_FIX).then(|| previous.category.clone())
}

/// A fetched batch: every parsed message, the ones already decided, and the ones the model sees.
struct Batch {
    parsed: Vec<(u32, Mail)>,
    decided: BTreeMap<u32, Decision>,
    for_model: Vec<(String, Mail)>,
}

/// Parses the batch and decides what the user's earlier choice or the rules can decide.
fn sort_out(ctx: &Ctx, account: &Account, fetched: &[Fetch], seen: &HashMap<String, Entry>, inbox: &str) -> Batch {
    let mut batch = Batch {
        parsed: Vec::new(),
        decided: BTreeMap::new(),
        for_model: Vec::new(),
    };
    for fetch in fetched {
        let (Some(uid), Some(body)) = (fetch.uid, fetch.body()) else {
            continue;
        };
        let mut mail = parse(body);
        mail.unread = !flags_of(fetch).iter().any(|flag| flag.contains("Seen"));
        if let Some(category) = user_decision(seen.get(&mail.message_id), inbox) {
            // the user already decided; the same rule would send it back again
            batch.decided.insert(uid, (category, USER_FIX.into(), true));
        } else {
            let rule = tokio::task::block_in_place(|| verdict(&ctx.paths, &mail, account));
            if let Some(rule) = &rule {
                batch
                    .decided
                    .insert(uid, (rule.category.to_string(), rule.reason.clone(), false));
            }
            if rule.as_ref().map_or(true, |x| x.summarize) {
                batch.for_model.push((uid.to_string(), mail.clone()));
            }
        }
        batch.parsed.push((uid, mail));
    }
    batch
}

/// The log entry of one message and where it goes (a folder name, "keep" or "delete").
fn entry_for(
    batch: &Batch,
    verdicts: &HashMap<String, ModelVerdict>,
    seen: &HashMap<String, Entry>,
    account: &Account,
    (uid, mail): (u32, &Mail),
    backlog: bool,
) -> (String, Entry) {
    let model = verdicts.get(&uid.to_string());
    let (category, reason, fixed) = match (batch.decided.get(&uid), model) {
        (Some(decision), _) => decision.clone(),
        (None, Some(verdict)) => (verdict.category.clone(), verdict.reason.clone(), false),
        (None, None) => (
            "normal".into(),
            "brak oceny modelu - zostawione w skrzynce".into(),
            false,
        ),
    };
    let mut summary = model.map(|x| x.summary.clone()).unwrap_or_default();
    if fixed && summary.is_empty() {
        summary = seen
            .get(&mail.message_id)
            .map(|x| x.summary.clone())
            .unwrap_or_default();
    }
    // the user's correction stays where they put it (the inbox)
    let target = if fixed {
        "keep".to_string()
    } else {
        account
            .handling
            .get(&category)
            .cloned()
            .unwrap_or_else(|| "keep".into())
    };
    let entry = Entry {
        at: now(),
        account: account.name.clone(),
        uid,
        message_id: mail.message_id.clone(),
        from_name: mail.from_name.clone(),
        from_addr: mail.from_addr.clone(),
        subject: crate::text::truncate_chars(&mail.subject, LOGGED_SUBJECT_CHARS),
        category,
        summary,
        reason,
        unread: mail.unread,
        backlog,
        user_fixed: fixed,
        ..Default::default()
    };
    (target, entry)
}

/// Moves each group to its target; the server folder each target ended up in.
async fn move_groups(
    ctx: &Ctx,
    account: &Account,
    imap: &mut Imap,
    inbox: &str,
    groups: &BTreeMap<String, Vec<u32>>,
) -> BTreeMap<String, String> {
    let mut folders = BTreeMap::new();
    for (target, group) in groups {
        let folder = match imap.move_to(group, target).await {
            Ok(Some(folder)) => folder,
            Ok(None) if target == "delete" => "usunieta".into(),
            Ok(None) => inbox.to_string(),
            Err(e) => {
                ctx.log(&format!("[{}] nie udalo sie przeniesc do {target}: {e}", account.name));
                inbox.to_string()
            }
        };
        folders.insert(target.clone(), folder);
    }
    folders
}

pub async fn handle(
    ctx: &Ctx,
    account: &Account,
    imap: &mut Imap,
    inbox: &str,
    uids: &[u32],
    backlog: bool,
) -> Result<()> {
    let fetched = imap.fetch(uids, "(BODY.PEEK[] FLAGS)").await?;
    let seen = log::last_by_message_id(&ctx.paths, &account.name);
    let batch = sort_out(ctx, account, &fetched, &seen, inbox);
    let verdicts =
        tokio::task::block_in_place(|| classify(&batch.for_model, account, ctx.lang(), "mail", &|text| ctx.log(text)));

    let mut entries = Vec::new();
    let mut groups: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for (uid, mail) in &batch.parsed {
        let (target, entry) = entry_for(&batch, &verdicts, &seen, account, (*uid, mail), backlog);
        groups.entry(target.clone()).or_default().push(*uid);
        entries.push((target, entry));
    }

    let folders = move_groups(ctx, account, imap, inbox, &groups).await;
    let mut out = Vec::new();
    for (target, mut entry) in entries {
        entry.folder = folders.get(&target).cloned().unwrap_or_else(|| inbox.to_string());
        let old = if backlog { " (stara)" } else { "" };
        ctx.log(&format!(
            "[{}]{old} {}: {} | {} -> {} ({})",
            account.name,
            label(&entry.category, ctx.lang()),
            entry.from_addr,
            crate::text::truncate_chars(&entry.subject, WATCH_LOG_SUBJECT_CHARS),
            entry.folder,
            entry.reason
        ));
        out.push(entry);
    }

    let announce = account.list("announce");
    let important = out.iter().any(|x| announce.contains(&x.category));
    log::add(&ctx.paths, out, ctx.config.f64_or("mail.log_days", DEFAULT_LOG_DAYS));
    if !backlog && important {
        if let Ok(mut pending) = ctx.pending.lock() {
            pending.report = true;
        }
    }
    Ok(())
}

pub fn backlog_report(ctx: &Ctx, account: &Account, started: f64) {
    let entries: Vec<Entry> = log::load(&ctx.paths)
        .into_iter()
        .filter(|e| e.backlog && e.account == account.name && e.at >= started)
        .collect();
    let count = entries.len();
    let intro = if ctx.lang() == "pl" {
        format!(
            "Przejrzałam starą pocztę na koncie {}: {count} {}.",
            account.name,
            if count == 1 { "wiadomość" } else { "wiadomości" }
        )
    } else {
        format!("I went through the old mail in {}: {count} e-mails.", account.name)
    };
    let phrases = ctx.config.strs("wake.phrases");
    let text = if entries.is_empty() {
        intro
    } else {
        let options = ReportOptions {
            lang: ctx.lang(),
            intro: &intro,
            names: REPORT_NAMES,
            multi_account: false,
            wake_phrases: &phrases,
        };
        report(&entries, &options)
    };
    ctx.log(&format!("[{}] przeglad starej poczty zakonczony: {text}", account.name));
    ctx.queue_text(text);
}
