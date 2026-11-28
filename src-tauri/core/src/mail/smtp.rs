//! Writing and sending: a reply or a new mail (with the account's signature and the quoted
//! original), sent over SMTP of the same server by default, with a copy in Sent (or saved as a
//! draft in Drafts) and the original marked as answered.

use std::time::Duration;

use lettre::message::header::ContentType;
use lettre::message::Mailbox;
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use super::accounts::Account;
use super::imap::{self, Imap};
use crate::error::{AppError, Result};

/// Seconds to wait for the server: a login test, a real send.
const TEST_TIMEOUT_SECS: u64 = 20;
const SEND_TIMEOUT_SECS: u64 = 60;
/// How much of the raw message a dry run shows.
const PREVIEW_CHARS: usize = 6000;

pub struct Draft {
    pub to: String,
    pub cc: Option<String>,
    pub subject: String,
    pub text: String,
    pub in_reply_to: Option<String>,
    pub references: Option<String>,
    pub quote: Option<String>,
}

fn mailboxes(list: &str) -> Result<Vec<Mailbox>> {
    split_addresses(list)
        .iter()
        .map(|address| {
            address
                .parse::<Mailbox>()
                .map_err(|e| AppError::msg(format!("Zly adres '{address}': {e}")))
        })
        .collect()
}

/// "a@x, \"B, C\" <b@y>" -> the addresses (commas inside quotes stay).
pub fn split_addresses(list: &str) -> Vec<String> {
    let (mut out, mut current, mut quoted) = (Vec::new(), String::new(), false);
    for c in list.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                current.push(c);
            }
            ',' if !quoted => out.push(std::mem::take(&mut current)),
            _ => current.push(c),
        }
    }
    out.push(current);
    out.into_iter()
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

/// The body as sent: the text, the account's signature, then the quoted original.
fn body_of(account: &Account, draft: &Draft) -> String {
    let mut body = draft.text.trim_end().to_string();
    let signature = account.text("signature");
    if !signature.is_empty() {
        body += &format!("\n\n-- \n{signature}");
    }
    if let Some(quote) = &draft.quote {
        body += &format!("\n\n{quote}");
    }
    body + "\n"
}

pub fn compose(account: &Account, draft: &Draft) -> Result<Message> {
    let from = format!("{} <{}>", account.text("display_name"), account.address)
        .trim()
        .parse::<Mailbox>()
        .map_err(|e| AppError::msg(e.to_string()))?;
    let domain = account.address.rsplit('@').next().unwrap_or("localhost");
    let mut builder = Message::builder()
        .from(from)
        .subject(&draft.subject)
        .date_now()
        .message_id(Some(format!("<{}@{domain}>", uuid::Uuid::new_v4().simple())));
    for mailbox in mailboxes(&draft.to)? {
        builder = builder.to(mailbox);
    }
    for mailbox in mailboxes(draft.cc.as_deref().unwrap_or(""))? {
        builder = builder.cc(mailbox);
    }
    if let Some(id) = &draft.in_reply_to {
        let references = draft
            .references
            .as_ref()
            .map(|earlier| format!("{earlier} {id}"))
            .unwrap_or_else(|| id.clone());
        builder = builder.in_reply_to(id.clone());
        builder = builder.references(references.trim().to_string());
    }
    builder
        .header(ContentType::TEXT_PLAIN)
        .body(body_of(account, draft))
        .map_err(|e| AppError::msg(e.to_string()))
}

/// The account's setting, or `fallback` when it is empty.
fn text_or(account: &Account, key: &str, fallback: impl FnOnce() -> String) -> String {
    Some(account.text(key))
        .filter(|x| !x.is_empty())
        .unwrap_or_else(fallback)
}

fn default_port(security: &str) -> u16 {
    match security {
        "ssl" => 465,
        "starttls" => 587,
        _ => 25,
    }
}

fn transport(account: &Account, timeout: u64) -> Result<(AsyncSmtpTransport<Tokio1Executor>, String, u16, String)> {
    let default_security = if account.security() == "ssl" { "ssl" } else { "starttls" };
    let security = text_or(account, "smtp_security", || default_security.into());
    let host = text_or(account, "smtp_host", || account.host());
    let port = match account.number("smtp_port", 0.0) as u16 {
        0 => default_port(&security),
        port => port,
    };
    crate::runtime::install_tls();
    let params = TlsParameters::builder(host.clone())
        .dangerous_accept_invalid_certs(!account.flag("verify_tls", true))
        .build_rustls()
        .map_err(|e| AppError::Mail(e.to_string()))?;
    let tls = match security.as_str() {
        "ssl" => Tls::Wrapper(params),
        "starttls" => Tls::Required(params),
        _ => Tls::None,
    };
    let mut builder = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&host)
        .port(port)
        .tls(tls)
        .timeout(Some(Duration::from_secs(timeout)));
    if security != "none" || account.flag("smtp_auth", false) {
        let user = text_or(account, "smtp_user", || account.user());
        let password = text_or(account, "smtp_password", || account.text("password"));
        builder = builder.credentials(Credentials::new(user, password));
    }
    Ok((builder.build(), host, port, security))
}

/// Logs in to SMTP without sending: "host:port, security".
pub async fn test(account: &Account) -> Result<String> {
    let (transport, host, port, security) = transport(account, TEST_TIMEOUT_SECS)?;
    transport
        .test_connection()
        .await
        .map_err(|e| AppError::Mail(e.to_string()))?;
    Ok(format!("SMTP {host}:{port}, {security}"))
}

/// Sends (or saves as a draft) and keeps a copy on the IMAP server; a description of what happened.
pub async fn deliver(
    account: &Account,
    message: Message,
    draft: bool,
    dry_run: bool,
    imap: Option<&mut Imap>,
    answered: Option<(String, u32)>,
) -> Result<String> {
    let raw = message.formatted();
    if dry_run {
        return Ok(format!(
            "=== PODGLAD (nic nie wyslano) ===\n{}",
            String::from_utf8_lossy(&raw)
                .chars()
                .take(PREVIEW_CHARS)
                .collect::<String>()
        ));
    }
    if !draft {
        transport(account, SEND_TIMEOUT_SECS)?
            .0
            .send(message.clone())
            .await
            .map_err(|e| AppError::Mail(e.to_string()))?;
    }

    // the caller's connection when it has one, else our own for the copy
    let mut own = None;
    let connection = match imap {
        Some(given) => Some(given),
        None => {
            own = imap::connect(account).await.ok();
            own.as_mut()
        }
    };
    let copy = match connection {
        Some(connection) => store_copy(connection, &raw, draft, answered)
            .await
            .unwrap_or_else(|e| format!("(nie zapisano kopii: {e})")),
        None => "(nie zapisano kopii: brak polaczenia IMAP)".into(),
    };
    if let Some(connection) = own {
        connection.logout().await;
    }

    let head = |name: &str| message.headers().get_raw(name).map(str::to_string).unwrap_or_default();
    let cc = Some(head("Cc"))
        .filter(|x| !x.is_empty())
        .map(|x| format!(", DW: {x}"))
        .unwrap_or_default();

    Ok(format!(
        "{} do: {}{cc} | temat: {} | kopia: {copy}",
        if draft { "Zapisano szkic" } else { "Wyslano" },
        head("To"),
        head("Subject")
    ))
}

async fn store_copy(imap: &mut Imap, raw: &[u8], draft: bool, answered: Option<(String, u32)>) -> Result<String> {
    let (folder, flags) = if draft {
        (
            imap.special_folder("Drafts", &["Drafts", "Szkice", "INBOX.Drafts"])
                .await?,
            "(\\Draft \\Seen)",
        )
    } else {
        (
            imap.special_folder("Sent", &["Sent", "Wysłane", "Sent Items", "INBOX.Sent"])
                .await?,
            "(\\Seen)",
        )
    };
    imap.session
        .append(imap::quote(&folder), Some(flags), None, raw)
        .await
        .map_err(imap::err)?;
    if let (Some((original_folder, uid)), false) = (answered, draft) {
        imap.select(&original_folder).await?;
        imap.flag(&[uid], "\\Answered").await?;
    }
    Ok(folder)
}
