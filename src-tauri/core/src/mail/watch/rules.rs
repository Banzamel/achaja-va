//! Verdicts without a model: the server's antivirus and antispam headers, executable or macro
//! attachments (also inside zip files, and encrypted archives), Windows Defender, and the
//! user's important and ignored senders.

use std::io::Cursor;
use std::path::PathBuf;

use crate::mail::accounts::Account;
use crate::mail::neutral::sender_matches;
use crate::mail::parse::{Attachment, Mail};
use crate::paths::Paths;

const MAX_SCAN_BYTES: usize = 50 * 1024 * 1024;
/// Real-time protection removes a threat within this time of it being written.
const REALTIME_WAIT: std::time::Duration = std::time::Duration::from_millis(1500);
/// MpCmdRun's exit code when it found a threat.
const DEFENDER_FOUND: i32 = 2;
/// Longest extension kept for a written attachment.
const MAX_EXTENSION_CHARS: usize = 10;

pub struct Verdict {
    pub category: &'static str,
    pub reason: String,
    /// The model still writes a summary (the user hears about this one).
    pub summarize: bool,
}

/// The names inside a zip attachment, and whether any of them is encrypted.
fn zip_contents(attachment: &Attachment) -> (Vec<String>, bool) {
    let (mut names, mut encrypted) = (Vec::new(), false);
    let Ok(mut archive) = zip::ZipArchive::new(Cursor::new(&attachment.data)) else {
        return (names, encrypted);
    };
    for i in 0..archive.len() {
        if let Ok(file) = archive.by_index_raw(i) {
            names.push(file.name().to_string());
            encrypted |= file.encrypted();
        }
    }
    (names, encrypted)
}

pub fn blocked_attachment(attachment: &Attachment, blocked: &[String]) -> Option<String> {
    let mut names = vec![attachment.name.clone()];
    let mut encrypted = false;
    if attachment.name.to_lowercase().ends_with(".zip") && !attachment.data.is_empty() {
        let (inside, any_encrypted) = zip_contents(attachment);
        names.extend(inside);
        encrypted = any_encrypted;
    }
    for name in &names {
        let ext = name.rsplit_once('.').map(|(_, x)| x.to_lowercase()).unwrap_or_default();
        if !ext.is_empty() && blocked.iter().any(|x| x == &ext) {
            return Some(format!("niebezpieczny zalacznik: {name}"));
        }
    }
    encrypted.then(|| "zaszyfrowane archiwum w zalaczniku".to_string())
}

fn defender() -> PathBuf {
    let program_files = std::env::var_os("ProgramFiles")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
    program_files.join("Windows Defender").join("MpCmdRun.exe")
}

/// Scans the attachments with Windows Defender; a description of the threat or None.
pub fn defender_scan(paths: &Paths, attachments: &[Attachment]) -> Option<String> {
    let exe = defender();
    let total: usize = attachments.iter().map(|x| x.size).sum();
    if !exe.exists() || attachments.is_empty() || total > MAX_SCAN_BYTES {
        return None;
    }
    let folder = paths.state().join("mail").join("scan").join(format!(
        "{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&folder).ok()?;
    let result = (|| {
        let mut files = Vec::new();
        for (i, attachment) in attachments.iter().enumerate() {
            let ext: String = attachment
                .name
                .rsplit_once('.')
                .map(|(_, x)| x.chars().take(MAX_EXTENSION_CHARS).collect())
                .unwrap_or_else(|| "bin".into());
            let path = folder.join(format!("{i}.{ext}"));
            if std::fs::write(&path, &attachment.data).is_err() {
                return Some(format!("Windows Defender zablokowal zalacznik {}", attachment.name));
            }
            files.push((attachment.name.clone(), path));
        }
        std::thread::sleep(REALTIME_WAIT);
        if let Some((name, _)) = files.iter().find(|(_, path)| !path.exists()) {
            return Some(format!("Windows Defender usunal zalacznik {name}"));
        }
        let scan = crate::process::hidden(&exe)
            .args(["-Scan", "-ScanType", "3", "-File"])
            .arg(&folder)
            .arg("-DisableRemediation")
            .output()
            .ok()?;
        (scan.status.code() == Some(DEFENDER_FOUND))
            .then(|| "Windows Defender wykryl zagrozenie w zalaczniku".to_string())
    })();
    let _ = std::fs::remove_dir_all(&folder);
    result
}

pub fn verdict(paths: &Paths, mail: &Mail, account: &Account) -> Option<Verdict> {
    let found = |category, reason: &str, summarize| {
        Some(Verdict {
            category,
            reason: reason.to_string(),
            summarize,
        })
    };
    if mail.server_virus {
        return found("threat", "antywirus serwera", false);
    }
    let blocked = account.list("blocked_extensions");
    if let Some(reason) = mail.attachments.iter().find_map(|x| blocked_attachment(x, &blocked)) {
        return found("threat", &reason, true);
    }
    if account.flag("scan_attachments", true) && !mail.attachments.is_empty() {
        if let Some(reason) = defender_scan(paths, &mail.attachments) {
            return found("threat", &reason, true);
        }
    }
    let spoofed = mail.auth.contains("dmarc=fail");
    let important = sender_matches(&mail.from_addr, &account.list("important_senders"));
    if important && !spoofed {
        return found("important", "nadawca z listy waznych", true);
    }
    if sender_matches(&mail.from_addr, &account.list("ignored_senders")) {
        return found("normal", "nadawca z listy pomijanych", false);
    }
    if mail.server_spam && !important {
        return found("spam", "antyspam serwera", false);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_executables_and_macros() {
        let attachment = |name: &str| Attachment {
            name: name.into(),
            size: 1,
            data: vec![1],
        };
        let blocked = vec!["exe".to_string(), "docm".to_string()];
        assert!(blocked_attachment(&attachment("faktura.pdf.exe"), &blocked).is_some());
        assert!(blocked_attachment(&attachment("umowa.DOCM"), &blocked).is_some());
        assert!(blocked_attachment(&attachment("zdjecie.jpg"), &blocked).is_none());
    }
}
