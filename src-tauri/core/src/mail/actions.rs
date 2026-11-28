//! The mail actions on one logged message: reading it, moving it (a correction, or back to the
//! inbox) and replying to it.

use super::accounts::{find_account, lang, CATEGORIES};
use super::log::{self, USER_FIX};
use super::neutral::{fenced, neutral};
use super::parse::{format_addr, parse, Mail};
use super::report::label;
use super::{find, imap, smtp};
use crate::config::Config;
use crate::error::{AppError, Result};
use crate::paths::Paths;

/// How much of a message body is shown to the session.
const SHOWN_BODY_CHARS: usize = 8000;
/// How many lines of the original a reply quotes.
const QUOTED_LINES: usize = 80;
const REPLY_PREFIXES: &[&str] = &["re:", "odp:", "aw:"];

pub fn read_body(file: &str) -> Result<String> {
    let text = crate::json::read_text(std::path::Path::new(file))
        .unwrap_or_default()
        .trim()
        .to_string();
    if text.is_empty() {
        return Err(AppError::msg("Plik z trescia jest pusty."));
    }
    Ok(text)
}

/// " | <label>: <value>" when there is a value, nothing otherwise.
fn optional(label: &str, value: &str) -> String {
    if value.is_empty() {
        String::new()
    } else {
        format!(" | {label}: {value}")
    }
}

/// The header lines of a message, neutralised (they come from the sender).
fn header_lines(mail: &Mail) -> Vec<String> {
    let mut lines = vec![
        format!(
            "Od: {} <{}>{}",
            mail.from_name,
            mail.from_addr,
            optional("Odpowiedz do", &mail.reply_to)
        ),
        format!("Do: {}{}", mail.to, optional("DW", &mail.cc)),
        format!("Data: {}", mail.date),
        format!("Temat: {}", mail.subject),
    ];
    if !mail.attachments.is_empty() {
        let attachments: Vec<String> = mail
            .attachments
            .iter()
            .map(|x| format!("{} ({} KB)", x.name, x.size / 1024))
            .collect();
        lines.push(format!("Zalaczniki: {}", attachments.join(", ")));
    }
    lines.iter().map(|line| neutral(line, true)).collect()
}

pub async fn show(paths: &Paths, config: &Config, id: u64) -> Result<()> {
    let entry = log::get(paths, id)?;
    let account = find_account(config, &entry.account)?;
    let mut imap = imap::connect(&account).await?;
    let (folder, _, raw) = find::fetch_entry(&mut imap, &account, &entry).await?;
    imap.logout().await;

    let mail = parse(&raw);
    println!("Folder: {folder}");
    if !mail.auth.is_empty() {
        println!("Uwierzytelnienie: {}", mail.auth);
    }
    let body = if mail.text.is_empty() {
        "(brak tresci tekstowej)".to_string()
    } else {
        crate::text::truncate_chars(&mail.text, SHOWN_BODY_CHARS)
    };
    println!("{}", fenced(&format!("{}\n\n{body}", header_lines(&mail).join("\n"))));
    Ok(())
}

pub async fn move_entry(paths: &Paths, config: &Config, id: u64, target: &str) -> Result<()> {
    let entry = log::get(paths, id)?;
    let account = find_account(config, &entry.account)?;
    let wanted = target.to_lowercase();
    let (dest_name, category) = if wanted == "inbox" {
        (account.folder(), "normal".to_string())
    } else if CATEGORIES.contains(&wanted.as_str()) {
        let handling = account.handling.get(&wanted).cloned().unwrap_or_else(|| "keep".into());
        let folder = if handling == "keep" { account.folder() } else { handling };
        (folder, wanted.clone())
    } else {
        return Err(AppError::msg(format!(
            "Nieznany cel '{target}'. Dostepne: inbox, {}.",
            CATEGORIES.join(", ")
        )));
    };

    let mut imap = imap::connect(&account).await?;
    let found = find::locate(&mut imap, &account, &entry).await?;
    let Some((folder, uid)) = found else {
        imap.logout().await;
        return Err(AppError::msg(
            "Nie znalazlam tej wiadomosci na serwerze (juz usunieta).",
        ));
    };
    let dest = if dest_name == "delete" {
        "usunieta".to_string()
    } else {
        imap.server_folder(&dest_name).await
    };
    if dest != folder {
        imap.move_to(&[uid], &dest_name).await?;
    }
    imap.logout().await;

    let (new_category, new_folder) = (category.clone(), dest.clone());
    log::update(paths, entry.id, move |e| {
        e.category = new_category.clone();
        e.folder = new_folder.clone();
        e.reason = USER_FIX.into();
        e.user_fixed = true;
    });
    println!(
        "Wiadomosc [{}] -> {dest} (kategoria: {}).",
        entry.id,
        label(&category, lang(config))
    );
    Ok(())
}

/// "Reply all": everyone on To and Cc except this account and the sender.
fn reply_all_cc(mail: &Mail, own_address: &str) -> Option<String> {
    let me = own_address.to_lowercase();
    let others: Vec<String> = smtp::split_addresses(&format!("{}, {}", mail.to, mail.cc))
        .into_iter()
        .filter(|x| {
            let addr = x.rsplit('<').next().unwrap_or(x).trim_end_matches('>').to_lowercase();
            addr != me && addr != mail.from_addr
        })
        .collect();
    Some(others.join(", ")).filter(|cc| !cc.is_empty())
}

fn reply_subject(subject: &str) -> String {
    let lower = subject.to_lowercase();
    if REPLY_PREFIXES.iter().any(|prefix| lower.starts_with(prefix)) {
        subject.to_string()
    } else {
        format!("Re: {subject}")
    }
}

/// The reply to `mail`: addressed, threaded and with the original quoted under it.
fn reply_draft(mail: &Mail, own_address: &str, text: String, all: bool, lang: &str) -> smtp::Draft {
    let to = if mail.reply_to.is_empty() {
        format_addr(&mail.from_name, &mail.from_addr)
    } else {
        mail.reply_to.clone()
    };
    let wrote = if lang == "pl" { "napisał(a)" } else { "wrote" };
    let quoted: Vec<String> = mail
        .text
        .lines()
        .take(QUOTED_LINES)
        .map(|line| format!("> {line}"))
        .collect();
    let who = if mail.from_name.is_empty() {
        &mail.from_addr
    } else {
        &mail.from_name
    };
    smtp::Draft {
        to,
        cc: if all { reply_all_cc(mail, own_address) } else { None },
        subject: reply_subject(&mail.subject),
        text,
        in_reply_to: Some(mail.message_id.clone()).filter(|x| !x.is_empty()),
        references: Some(mail.references.clone()).filter(|x| !x.is_empty()),
        quote: Some(format!("{}, {who} {wrote}:\n{}", mail.date, quoted.join("\n"))),
    }
}

pub async fn reply(
    paths: &Paths,
    config: &Config,
    id: u64,
    text_file: &str,
    all: bool,
    draft: bool,
    dry_run: bool,
) -> Result<()> {
    let entry = log::get(paths, id)?;
    let account = find_account(config, &entry.account)?;
    let text = read_body(text_file)?;
    let mut imap = imap::connect(&account).await?;
    let (folder, uid, raw) = find::fetch_entry(&mut imap, &account, &entry).await?;

    let mail = parse(&raw);
    let reply = reply_draft(&mail, &account.address, text, all, lang(config));
    let message = smtp::compose(&account, &reply)?;
    let out = smtp::deliver(&account, message, draft, dry_run, Some(&mut imap), Some((folder, uid))).await;
    imap.logout().await;
    println!("{}", out?);
    Ok(())
}
