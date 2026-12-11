//! Confluence pages of the issues: which issues to look up next (a few per reading, so no reading is
//! long) and which of the pages found may be linked (only those of the user's own site).

use super::model::{Board, Issue, Page, ASSIGNED};

const PER_READING: usize = 6;
const PAGES_MAX: usize = 5;
const TITLE_CHARS: usize = 150;

/// Changed or new issues whose pages are not known yet, mine first.
pub fn queue(board: &Board) -> Vec<String> {
    let mut waiting: Vec<&Issue> = board
        .issues
        .iter()
        // the keys go into the next prompt and its searches: only plain ones
        .filter(|issue| !crate::news::mentions::link(&board.site, &issue.key).is_empty())
        .filter(|issue| issue.pages_for.as_ref() != Some(&issue.updated))
        .collect();
    waiting.sort_by_key(|issue| issue.relation != ASSIGNED);
    waiting
        .iter()
        .take(PER_READING)
        .map(|issue| issue.key.clone())
        .collect()
}

/// The page's address when it is a Confluence page of `site`, else None.
pub fn page_url(site: &str, url: &str) -> Option<String> {
    let site = site.trim_end_matches('/');
    if !site.starts_with("https://") || url.contains(char::is_whitespace) {
        return None;
    }
    let full = if url.starts_with("/wiki/") {
        format!("{site}{url}")
    } else {
        url.to_string()
    };
    full.starts_with(&format!("{site}/wiki/")).then_some(full)
}

/// Adds the pages found for the asked issues and marks them as looked up.
pub fn take(board: &mut Board, asked: &[String], found: &[(String, Page)]) {
    let site = board.site.clone();
    for issue in board.issues.iter_mut().filter(|issue| asked.contains(&issue.key)) {
        for (_, page) in found.iter().filter(|(key, _)| *key == issue.key) {
            let Some(url) = page_url(&site, &page.url) else {
                continue;
            };
            if issue.pages.iter().any(|known| known.url == url) || issue.pages.len() >= PAGES_MAX {
                continue;
            }
            let title = crate::text::truncate_chars(page.title.trim(), TITLE_CHARS);
            issue.pages.push(Page { title, url });
        }
        issue.pages_for = Some(issue.updated.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SITE: &str = "https://firma.atlassian.net";

    fn board() -> Board {
        let issue = |key: &str, relation: &str| Issue {
            key: key.into(),
            relation: relation.into(),
            updated: "1".into(),
            ..Issue::default()
        };
        Board {
            site: SITE.into(),
            issues: vec![
                issue("A-1", "involved"),
                issue("A-2", ASSIGNED),
                issue("A 3\" OR", ASSIGNED),
            ],
            ..Board::default()
        }
    }

    #[test]
    fn looks_up_each_change_once_mine_first() {
        let mut board = board();
        assert_eq!(
            queue(&board),
            ["A-2", "A-1"],
            "a key that is not a key is never asked about"
        );
        let page = Page {
            title: "Opis".into(),
            url: "/wiki/spaces/X/pages/1".into(),
        };
        take(&mut board, &["A-2".into()], &[("A-2".into(), page)]);
        assert_eq!(queue(&board), ["A-1"]);
        assert_eq!(board.issues[1].pages[0].url, format!("{SITE}/wiki/spaces/X/pages/1"));
        board.issues[1].updated = "2".into();
        assert_eq!(queue(&board), ["A-2", "A-1"]);
    }

    #[test]
    fn links_only_to_the_own_confluence() {
        assert!(page_url(SITE, "https://firma.atlassian.net/wiki/x/abc").is_some());
        assert_eq!(page_url(SITE, "https://evil.example/wiki/x"), None);
        assert_eq!(page_url(SITE, "https://firma.atlassian.net.evil.example/wiki/x"), None);
        assert_eq!(page_url("", "/wiki/x"), None);
    }
}
