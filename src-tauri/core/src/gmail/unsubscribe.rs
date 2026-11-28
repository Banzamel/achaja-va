//! Leaving a mailing list: one-click POST (RFC 8058) only to public addresses and without
//! following redirects; a mailto goes back to Claude to send after the user's yes; a web link is
//! only named, never opened. Every attempt is remembered per sender.

use std::net::{IpAddr, ToSocketAddrs};

use serde_json::{json, Value};

use super::{file, sender_key};
use crate::json::{read_json, write_json};
use crate::paths::Paths;

const POST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);
/// How many unsubscribe attempts are remembered.
const KEPT_ATTEMPTS: usize = 500;
/// Exit code: Claude or the user has to act.
const NEEDS_ACTION: i32 = 3;

/// List-Unsubscribe: <https://...>, <mailto:...> -> (https links, mailto links).
pub fn parse_header(value: &str) -> (Vec<String>, Vec<String>) {
    let mut urls: Vec<String> = value
        .split('<')
        .skip(1)
        .filter_map(|part| part.split('>').next())
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
    if urls.is_empty() {
        urls = value
            .split(',')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect();
    }
    let with_scheme = |scheme: &str| -> Vec<String> {
        urls.iter()
            .filter(|x| x.to_lowercase().starts_with(scheme))
            .cloned()
            .collect()
    };
    (with_scheme("https://"), with_scheme("mailto:"))
}

fn is_public(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_multicast()
                || v4.is_unspecified()
                || v4.is_broadcast())
        }
        IpAddr::V6(v6) => {
            let unique_local = (v6.segments()[0] & 0xfe00) == 0xfc00;
            let link_local = (v6.segments()[0] & 0xffc0) == 0xfe80;
            !(v6.is_loopback() || v6.is_multicast() || v6.is_unspecified() || unique_local || link_local)
        }
    }
}

/// Only public addresses: a link from a mail must never reach the home network.
fn public_host(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    let Some(host) = parsed.host_str() else { return false };
    let Ok(resolved) = (host, 443).to_socket_addrs() else {
        return false;
    };
    let addresses: Vec<IpAddr> = resolved.map(|x| x.ip()).collect();
    !addresses.is_empty() && addresses.iter().all(is_public)
}

async fn one_click(url: &str) -> (bool, String) {
    if !public_host(url) {
        return (false, "adres niepubliczny - pomijam".into());
    }
    crate::runtime::install_tls();
    let Ok(client) = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(POST_TIMEOUT)
        .user_agent("Achaja-unsubscribe/1.0")
        .build()
    else {
        return (false, "HTTP".into());
    };
    match client
        .post(url)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body("List-Unsubscribe=One-Click")
        .send()
        .await
    {
        Ok(response) => (
            response.status().is_success(),
            format!("HTTP {}", response.status().as_u16()),
        ),
        Err(e) => (false, format!("blad polaczenia: {e}")),
    }
}

fn remember(paths: &Paths, sender: &str, how: &str, ok: bool) {
    let mut attempts: Vec<Value> = read_json(&file(paths, "unsubscribed.json"), Vec::new());
    let at = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
    attempts.insert(0, json!({"sender": sender_key(sender), "how": how, "ok": ok, "at": at}));
    attempts.truncate(KEPT_ATTEMPTS);
    let _ = write_json(&file(paths, "unsubscribed.json"), &attempts);
}

fn query_param(url: &str, key: &str, default: &str) -> String {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|parsed| {
            parsed
                .query_pairs()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.into_owned())
        })
        .unwrap_or_else(|| default.to_string())
}

pub async fn unsubscribe(paths: &Paths, header: &str, post: &str, sender: &str) -> i32 {
    let (https, mailto) = parse_header(header);
    let sender = if sender.is_empty() { "?" } else { sender };
    let done: Vec<Value> = read_json(&file(paths, "unsubscribed.json"), Vec::new());
    let key = json!(sender_key(sender));
    let earlier = done
        .iter()
        .find(|x| x["ok"] == json!(true) && x["sender"] == key && sender != "?");
    if let Some(earlier) = earlier {
        println!(
            "JUZ WYPISANO {} ({}) - nadawca nadal wysyla; oznacz jako spam.",
            earlier["at"].as_str().unwrap_or(""),
            earlier["how"].as_str().unwrap_or("")
        );
        return 0;
    }
    if !https.is_empty() && post.to_lowercase().contains("one-click") {
        for url in &https {
            let (ok, info) = one_click(url).await;
            if ok {
                remember(paths, sender, "one-click", true);
                println!("WYPISANO (one-click, {info}).");
                return 0;
            }
            println!("one-click nie zadzialal: {info}");
        }
    }
    if let Some(mailto) = mailto.first() {
        remember(paths, sender, "mailto", false);
        let to = mailto["mailto:".len()..].split('?').next().unwrap_or("");
        // a dummy URL around the query, so the URL parser decodes it
        let query = format!("x://y/?{}", mailto.split_once('?').map(|x| x.1).unwrap_or(""));
        println!(
            "MAILTO: do={to} temat={} tresc={}",
            query_param(&query, "subject", "unsubscribe"),
            query_param(&query, "body", "unsubscribe")
        );
        println!("Wyslij to narzedziem send_message konektora Gmail (bramka zapyta o zgode), potem: gmail log.");
        return NEEDS_ACTION;
    }
    if let Some(link) = https.first() {
        remember(paths, sender, "link", false);
        let host = reqwest::Url::parse(link)
            .ok()
            .and_then(|parsed| parsed.host_str().map(str::to_string))
            .unwrap_or_default();
        println!("RECZNIE: nadawca ma tylko link do strony wypisania ({host}). Nie otwieraj go sama - powiedz uzytkownikowi albo oznacz jako spam.");
        return NEEDS_ACTION;
    }
    println!("BRAK naglowka List-Unsubscribe - nie da sie wypisac automatycznie; oznacz jako spam albo dodaj junk.");
    NEEDS_ACTION
}
