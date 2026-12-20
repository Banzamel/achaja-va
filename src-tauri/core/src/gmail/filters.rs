//! Gmail filters Achaja proposes while tidying the mail: which mail gets which label (and whether
//! it skips the inbox), written as Gmail's own filter export file. The Claude connector can make
//! labels but not filters, so the file is imported in Gmail's settings through Claude in Chrome
//! (Settings → Filters and Blocked Addresses → Import filters).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Filter {
    /// The label the matching mail gets (Gmail makes it when it does not exist).
    pub label: String,
    /// Gmail's own search words for the sender, e.g. "faktury@firma.pl" or "@firma.pl".
    pub from: String,
    pub subject: String,
    /// Any other Gmail search words ("has the words").
    pub words: String,
    /// The mail skips the inbox and stays under its label.
    pub archive: bool,
    pub mark_read: bool,
    /// Why Achaja proposes it, for the user's question.
    pub note: String,
    /// "proposed", "approved" or "created".
    pub state: String,
}

pub const PROPOSED: &str = "proposed";
pub const APPROVED: &str = "approved";
pub const CREATED: &str = "created";

impl Filter {
    /// A filter must say what mail it is for and what happens to it.
    pub fn is_usable(&self) -> bool {
        let matches = [&self.from, &self.subject, &self.words]
            .iter()
            .any(|x| !x.trim().is_empty());
        matches && !self.label.trim().is_empty()
    }

    /// One line for the user: "Faktury ← od @firma.pl (poza skrzynką)".
    pub fn describe(&self) -> String {
        let mut parts = Vec::new();
        if !self.from.is_empty() {
            parts.push(format!("od {}", self.from));
        }
        if !self.subject.is_empty() {
            parts.push(format!("temat \"{}\"", self.subject));
        }
        if !self.words.is_empty() {
            parts.push(format!("zawiera \"{}\"", self.words));
        }
        let mut line = format!("{} <- {}", self.label, parts.join(", "));
        if self.archive {
            line.push_str(" (poza skrzynka)");
        }
        if self.mark_read {
            line.push_str(" (przeczytane)");
        }
        line
    }
}

/// Text inside an XML attribute in single quotes.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\'', "&apos;")
        .replace('"', "&quot;")
}

fn property(name: &str, value: &str) -> String {
    format!("<apps:property name='{name}' value='{}'/>", escape(value.trim()))
}

fn entry(filter: &Filter) -> String {
    let mut properties = Vec::new();
    for (name, value) in [
        ("from", &filter.from),
        ("subject", &filter.subject),
        ("hasTheWord", &filter.words),
    ] {
        if !value.trim().is_empty() {
            properties.push(property(name, value));
        }
    }
    properties.push(property("label", &filter.label));
    if filter.archive {
        properties.push(property("shouldArchive", "true"));
    }
    if filter.mark_read {
        properties.push(property("shouldMarkAsRead", "true"));
    }
    format!(
        "<entry><category term='filter'></category><title>Mail Filter</title><content></content>{}</entry>",
        properties.join("")
    )
}

/// Gmail's filter export format (the same file "Export" gives and "Import filters" takes).
pub fn xml(filters: &[Filter]) -> String {
    let entries: Vec<String> = filters.iter().filter(|f| f.is_usable()).map(entry).collect();
    format!(
        "<?xml version='1.0' encoding='UTF-8'?><feed xmlns='http://www.w3.org/2005/Atom' xmlns:apps='http://schemas.google.com/apps/2006'><title>Mail Filters</title>{}</feed>\n",
        entries.join("")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invoices() -> Filter {
        Filter {
            label: "Faktury".into(),
            from: "@dostawca.pl".into(),
            archive: true,
            ..Filter::default()
        }
    }

    #[test]
    fn writes_gmail_filter_entries() {
        let text = xml(&[invoices()]);
        assert!(text.contains("<apps:property name='from' value='@dostawca.pl'/>"));
        assert!(text.contains("<apps:property name='label' value='Faktury'/>"));
        assert!(text.contains("<apps:property name='shouldArchive' value='true'/>"));
        assert!(!text.contains("shouldMarkAsRead"));
    }

    #[test]
    fn skips_filters_without_a_match_and_escapes() {
        let empty = Filter {
            label: "X".into(),
            ..Filter::default()
        };
        let quoted = Filter {
            label: "R&D".into(),
            subject: "it's <new>".into(),
            ..Filter::default()
        };
        let text = xml(&[empty, quoted]);
        assert_eq!(text.matches("<entry>").count(), 1);
        assert!(text.contains("value='R&amp;D'") && text.contains("it&apos;s &lt;new&gt;"));
        assert_eq!(invoices().describe(), "Faktury <- od @dostawca.pl (poza skrzynka)");
    }
}
