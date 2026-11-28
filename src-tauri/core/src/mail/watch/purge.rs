//! The purge of Achaja's folders after delete_after_days, counted from the move (the log), not
//! from the date of the mail: a message moved lately stays even when it is old.

use super::Ctx;
use crate::error::Result;
use crate::json::now;
use crate::mail::accounts::Account;
use crate::mail::imap::{imap_date, Imap};
use crate::mail::log;
use crate::mail::parse::parse;

const DAY_SECS: f64 = 86400.0;
const DEFAULT_DELETE_AFTER_DAYS: f64 = 7.0;

/// Of `uids`, those whose Message-ID is not among `recent` (mail moved lately stays).
async fn not_recent(imap: &mut Imap, mut uids: Vec<u32>, recent: &[String]) -> Result<Vec<u32>> {
    if uids.is_empty() || recent.is_empty() {
        return Ok(uids);
    }
    let heads = imap.fetch(&uids, "BODY.PEEK[HEADER.FIELDS (MESSAGE-ID)]").await?;
    let keep: Vec<u32> = heads
        .iter()
        .filter(|head| {
            head.header()
                .is_some_and(|header| recent.contains(&parse(header).message_id))
        })
        .filter_map(|head| head.uid)
        .collect();
    uids.retain(|uid| !keep.contains(uid));
    Ok(uids)
}

pub async fn purge(ctx: &Ctx, account: &Account, imap: &mut Imap, inbox: &str) -> Result<()> {
    let days = account.number("delete_after_days", DEFAULT_DELETE_AFTER_DAYS);
    if days <= 0.0 {
        return Ok(());
    }
    let before = chrono::Local::now().date_naive() - chrono::Duration::days(days as i64);
    let cutoff = now() - days * DAY_SECS;
    let recent: Vec<String> = log::load(&ctx.paths)
        .into_iter()
        .filter(|e| e.account == account.name && e.at > cutoff && !e.message_id.is_empty())
        .map(|e| e.message_id)
        .collect();
    let mut names: Vec<String> = account
        .handling
        .values()
        .filter(|target| *target != "keep" && *target != "delete")
        .cloned()
        .collect();
    names.dedup();
    for name in names {
        let folder = imap.server_folder(&name).await;
        if folder == inbox || !imap.exists(&folder).await {
            continue;
        }
        imap.select(&folder).await?;
        let found = imap.search(&format!("BEFORE {}", imap_date(before))).await?;
        let old = not_recent(imap, found, &recent).await?;
        if old.is_empty() {
            continue;
        }
        imap.flag(&old, "\\Deleted").await?;
        imap.expunge(&old).await?;
        ctx.log(&format!(
            "[{}] usunieto z serwera {} wiadomosci starszych niz {days} dni z {folder}",
            account.name,
            old.len()
        ));
    }
    imap.select(inbox).await?;
    Ok(())
}
