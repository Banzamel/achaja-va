//! The mail accounts from the settings, for phone alerts while the mail watcher is off: new
//! messages of each inbox since the last check are read without marking them read (BODY.PEEK),
//! sorted by the same model call as the watcher's (no tools), and the important ones become
//! alerts. Nothing is moved or changed on the server. The first check of an account only notes
//! where its inbox ends, so old mail never floods the phone.

use serde_json::{json, Value};

use crate::config::Config;
use crate::error::Result;
use crate::mail::accounts::{accounts, Account};
use crate::mail::imap::connect;
use crate::mail::neutral::speak_name;
use crate::mail::parse::{parse, Mail};
use crate::mail::watch::classify::{classify, ModelVerdict};

const MAX_PER_CHECK: usize = 20;
const LOGGED_ERROR_CHARS: usize = 200;

/// The model call blocks; inside the phone loop's multi-thread runtime it must say so.
fn sort(mails: &[(String, Mail)], account: &Account, lang: &str) -> std::collections::HashMap<String, ModelVerdict> {
    let run = || classify(mails, account, lang, "phone", &|_| {});
    match tokio::runtime::Handle::try_current() {
        Ok(handle) if handle.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread => {
            tokio::task::block_in_place(run)
        }
        _ => run(),
    }
}

/// The alert of one message the model found important.
pub fn item(mail: &Mail, verdict: &ModelVerdict) -> Option<Value> {
    let matter = if verdict.summary.is_empty() {
        &mail.subject
    } else {
        &verdict.summary
    };
    (verdict.category == "important")
        .then(|| json!({"sender": speak_name(&mail.from_name, &mail.from_addr), "matter": matter}))
}

async fn check_account(account: &Account, lang: &str, state: &mut Value) -> Result<Vec<Value>> {
    let mut imap = connect(account).await?;
    let inbox = imap.server_folder(&account.folder()).await;
    let mailbox = imap.select(&inbox).await?;
    let validity = mailbox.uid_validity.map(u64::from);
    if state["uidvalidity"].as_u64() != validity {
        let last = imap.search("ALL").await?.into_iter().max().unwrap_or(0);
        *state = json!({"uidvalidity": validity, "last_uid": last});
        imap.logout().await;
        return Ok(Vec::new());
    }
    let last = state["last_uid"].as_u64().unwrap_or(0) as u32;
    let mut new: Vec<u32> = imap
        .search(&format!("UID {}:*", last + 1))
        .await?
        .into_iter()
        .filter(|uid| *uid > last)
        .collect();
    if let Some(max) = new.iter().max() {
        state["last_uid"] = json!(max);
    }
    new.reverse();
    new.truncate(MAX_PER_CHECK); // the newest ones after a long pause
    let fetched = imap.fetch(&new, "BODY.PEEK[]").await?;
    imap.logout().await;
    let mails: Vec<(String, Mail)> = fetched
        .iter()
        .filter_map(|fetch| Some((fetch.uid?.to_string(), parse(fetch.body()?))))
        .collect();
    if mails.is_empty() {
        return Ok(Vec::new());
    }
    let verdicts = sort(&mails, account, lang);
    Ok(mails
        .iter()
        .filter_map(|(id, mail)| verdicts.get(id).and_then(|verdict| item(mail, verdict)))
        .collect())
}

/// Alerts of all enabled accounts; `state` keeps each account's last UID. Errors go to `log`.
pub async fn check(config: &Config, lang: &str, state: &mut Value, log: &dyn Fn(&str)) -> Vec<Value> {
    let mut out = Vec::new();
    if !state.is_object() {
        *state = json!({});
    }
    for account in accounts(config, false) {
        let mut account_state = state[&account.name].clone();
        match check_account(&account, lang, &mut account_state).await {
            Ok(items) => out.extend(items),
            Err(e) => log(&format!(
                "[{}] {}",
                account.name,
                crate::text::truncate_chars(&e.to_string(), LOGGED_ERROR_CHARS)
            )),
        }
        state[&account.name] = account_state;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_important_mail_becomes_an_alert() {
        let mail = Mail {
            from_name: "Kasia".into(),
            from_addr: "k@x.pl".into(),
            subject: "Spotkanie".into(),
            ..Default::default()
        };
        let verdict = |category: &str, summary: &str| ModelVerdict {
            category: category.into(),
            summary: summary.into(),
            reason: String::new(),
        };
        assert_eq!(
            item(&mail, &verdict("important", "")),
            Some(json!({"sender": "Kasia", "matter": "Spotkanie"}))
        );
        assert_eq!(
            item(&mail, &verdict("important", "termin jutro")).map(|x| x["matter"].clone()),
            Some(json!("termin jutro"))
        );
        assert_eq!(item(&mail, &verdict("ad", "x")), None);
    }
}
