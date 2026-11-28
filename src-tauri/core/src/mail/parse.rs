//! A raw e-mail turned into what the triage and the commands need: sender, reply address,
//! subject, threading headers, the server's spam and virus verdicts, authentication results,
//! a plain-text body and the attachments.

use std::sync::OnceLock;

use mail_parser::{Address, HeaderValue, MessageParser, MimeHeaders};
use regex::Regex;

#[derive(Debug, Clone)]
pub struct Attachment {
    pub name: String,
    pub size: usize,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct Mail {
    pub from_name: String,
    pub from_addr: String,
    pub reply_to: String,
    pub to: String,
    pub cc: String,
    pub subject: String,
    pub date: String,
    pub message_id: String,
    pub references: String,
    pub auth: String,
    pub newsletter: bool,
    pub server_spam: bool,
    pub server_virus: bool,
    pub text: String,
    pub attachments: Vec<Attachment>,
    pub unread: bool,
}

fn addresses(list: Option<&Address>) -> Vec<(String, String)> {
    list.map(|list| {
        list.iter()
            .map(|x| {
                (
                    x.name().unwrap_or("").to_string(),
                    x.address().unwrap_or("").to_string(),
                )
            })
            .collect()
    })
    .unwrap_or_default()
}

pub fn format_addr(name: &str, addr: &str) -> String {
    if name.is_empty() {
        addr.to_string()
    } else {
        format!("\"{}\" <{addr}>", name.replace('"', ""))
    }
}

fn joined(list: &[(String, String)]) -> String {
    list.iter()
        .map(|(name, addr)| format_addr(name, addr))
        .collect::<Vec<_>>()
        .join(", ")
}

fn header_text(value: &HeaderValue) -> String {
    match value {
        HeaderValue::Text(text) => text.to_string(),
        HeaderValue::TextList(list) => list.iter().map(|x| x.as_ref()).collect::<Vec<_>>().join(" "),
        _ => String::new(),
    }
}

fn re(cell: &'static OnceLock<Option<Regex>>, pattern: &str) -> Option<&'static Regex> {
    cell.get_or_init(|| Regex::new(pattern).ok()).as_ref()
}

/// HTML to readable text (scripts and styles dropped, block ends as new lines).
pub fn html_to_text(html: &str) -> String {
    static DROP: OnceLock<Option<Regex>> = OnceLock::new();
    static BREAK: OnceLock<Option<Regex>> = OnceLock::new();
    static TAGS: OnceLock<Option<Regex>> = OnceLock::new();
    let mut text = html.to_string();
    for (cell, pattern, with) in [
        (&DROP, r"(?is)<(?:script|style|head)\b.*?</(?:script|style|head)>", " "),
        (&BREAK, r"(?i)<br\s*/?>|</p>|</div>|</tr>", "\n"),
        (&TAGS, r"<[^>]+>", " "),
    ] {
        if let Some(regex) = re(cell, pattern) {
            text = regex.replace_all(&text, with).into_owned();
        }
    }
    html_escape::decode_html_entities(&text).into_owned()
}

fn tidy(text: &str) -> String {
    static PARAS: OnceLock<Option<Regex>> = OnceLock::new();
    static SPACES: OnceLock<Option<Regex>> = OnceLock::new();
    let text = re(&PARAS, r"\n\s*\n+").map_or(text.to_string(), |x| x.replace_all(text, "\n\n").into_owned());
    let text = re(&SPACES, r"[ \t\r\x0c\x0b]+").map_or(text.clone(), |x| x.replace_all(&text, " ").into_owned());
    text.trim().to_string()
}

/// "dmarc=pass spf=fail ..." from Authentication-Results, sorted and without repeats.
fn auth_results(header: &str) -> String {
    static AUTH: OnceLock<Option<Regex>> = OnceLock::new();
    let mut found: Vec<String> = re(&AUTH, r"\b(?:dmarc|spf|dkim)=\w+")
        .map(|regex| regex.find_iter(header).map(|x| x.as_str().to_string()).collect())
        .unwrap_or_default();
    found.sort();
    found.dedup();
    found.join(" ")
}

pub fn parse(raw: &[u8]) -> Mail {
    let Some(message) = MessageParser::default().parse(raw) else {
        return Mail::default();
    };
    let from = addresses(message.from());
    let (from_name, from_addr) = from.first().cloned().unwrap_or_default();
    let raw_header = |name: &str| {
        message
            .header_raw(name)
            .map(|x| x.trim().to_string())
            .unwrap_or_default()
    };
    let auth = raw_header("Authentication-Results").to_lowercase();

    let spam_flag = raw_header("X-Spam-Flag").to_lowercase();
    let spam_status = raw_header("X-Spam-Status").to_lowercase();
    let spam = raw_header("X-Spam").to_lowercase();
    let server_spam = spam_flag == "yes" || spam_status.starts_with("yes") || spam == "yes" || spam == "true";
    let virus = format!("{} {}", raw_header("X-Virus-Status"), raw_header("X-Virus")).to_lowercase();
    let newsletter = !raw_header("List-Unsubscribe").is_empty() || !raw_header("List-Id").is_empty();

    // a real text/plain part when there is one, else our reading of the HTML
    let plain = message.text_bodies().find_map(|part| match &part.body {
        mail_parser::PartType::Text(text) => Some(text.to_string()),
        _ => None,
    });
    let text = plain.unwrap_or_else(|| message.body_html(0).map(|html| html_to_text(&html)).unwrap_or_default());
    let attachments = message
        .attachments()
        .map(|part| Attachment {
            name: part.attachment_name().unwrap_or("bez_nazwy").to_string(),
            size: part.contents().len(),
            data: part.contents().to_vec(),
        })
        .collect();
    let reply_to: Vec<String> = addresses(message.reply_to())
        .into_iter()
        .map(|(_, addr)| addr)
        .filter(|addr| !addr.is_empty())
        .collect();

    Mail {
        from_name: from_name.trim().trim_matches('"').to_string(),
        from_addr: from_addr.to_lowercase(),
        reply_to: reply_to.join(", "),
        to: joined(&addresses(message.to())),
        cc: joined(&addresses(message.cc())),
        subject: crate::text::squash(message.subject().unwrap_or("")),
        date: message.date().map(|date| date.to_rfc822()).unwrap_or_default(),
        message_id: message
            .message_id()
            .map(|id| format!("<{}>", id.trim_matches(['<', '>'])))
            .unwrap_or_default(),
        references: crate::text::squash(&header_text(message.references())),
        auth: auth_results(&auth),
        newsletter,
        server_spam,
        server_virus: virus.contains("infected") || virus.contains("virus found"),
        text: tidy(&text),
        attachments,
        unread: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_headers_body_and_verdicts() {
        let raw = b"From: \"Jan K\" <Jan@Firma.pl>\r\nReply-To: other@x.com\r\nTo: me@a.pl\r\nSubject: Faktura\r\n  nr 5\r\nMessage-ID: <abc@firma.pl>\r\nX-Spam-Status: Yes, score=9\r\nAuthentication-Results: mx; dmarc=fail; spf=pass\r\nList-Unsubscribe: <mailto:u@x>\r\nContent-Type: text/html\r\n\r\n<p>Hello&amp;bye</p><script>x</script>";
        let mail = parse(raw);
        assert_eq!(mail.from_name, "Jan K");
        assert_eq!(mail.from_addr, "jan@firma.pl");
        assert_eq!(mail.reply_to, "other@x.com");
        assert_eq!(mail.subject, "Faktura nr 5");
        assert_eq!(mail.message_id, "<abc@firma.pl>");
        assert!(mail.server_spam && mail.newsletter && !mail.server_virus);
        assert_eq!(mail.auth, "dmarc=fail spf=pass");
        assert_eq!(mail.text, "Hello&bye");
    }
}
