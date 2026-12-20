//! The labels and filters Achaja proposes for Gmail and how far each got (proposed → approved →
//! created), kept in state\gmail\filters.json. gmail.filters in config.json says whether a
//! proposal waits for the user's yes ("ask", the default), is created right away ("auto") or
//! whether filters are left out ("off"); gmail.labels switches label proposals off.

use super::file;
use super::filters::{self, Filter, APPROVED, CREATED, PROPOSED};
use crate::config::Config;
use crate::error::{AppError, Result};
use crate::json::{read_json, write_json, write_text};
use crate::paths::Paths;

pub const MODES: [&str; 3] = ["ask", "auto", "off"];

/// How filters are made: "ask", "auto" or "off".
pub fn mode(config: &Config) -> String {
    let mode = config.str_or("gmail.filters", "ask");
    if MODES.contains(&mode.as_str()) {
        mode
    } else {
        "ask".into()
    }
}

fn load(paths: &Paths) -> Vec<Filter> {
    read_json(&file(paths, "filters.json"), Vec::new())
}

fn save(paths: &Paths, list: &[Filter]) -> Result<()> {
    write_json(&file(paths, "filters.json"), list)
}

/// Adds a proposal (approved at once in "auto" mode); the same label and match is kept once.
pub fn propose(paths: &Paths, config: &Config, mut filter: Filter) -> Result<i32> {
    if mode(config) == "off" {
        println!("Filtry Gmaila sa wylaczone (gmail.filters = off) - zaproponuj tylko etykiete.");
        return Ok(0);
    }
    if !filter.is_usable() {
        return Err(AppError::msg(
            "Filtr potrzebuje etykiety i warunku: --from, --subject albo --words.",
        ));
    }
    let mut list = load(paths);
    let same = |other: &Filter| {
        other.label == filter.label
            && other.from == filter.from
            && other.subject == filter.subject
            && other.words == filter.words
    };
    if list.iter().any(same) {
        println!("Taki filtr juz jest na liscie.");
        return Ok(0);
    }
    filter.state = if mode(config) == "auto" { APPROVED } else { PROPOSED }.into();
    println!("{} [{}]", filter.describe(), filter.state);
    list.push(filter);
    save(paths, &list)?;
    Ok(0)
}

pub fn print(paths: &Paths, config: &Config) -> Result<i32> {
    println!(
        "Etykiety: {}. Filtry: {} (ask = po zgodzie, auto = od razu, off = wcale).",
        if config.bool_or("gmail.labels", true) {
            "proponuj"
        } else {
            "nie proponuj"
        },
        mode(config)
    );
    let list = load(paths);
    if list.is_empty() {
        println!("Brak propozycji filtrow.");
    }
    for (i, filter) in list.iter().enumerate() {
        let note = if filter.note.is_empty() {
            String::new()
        } else {
            format!(" - {}", filter.note)
        };
        println!("{}. [{}] {}{note}", i + 1, filter.state, filter.describe());
    }
    Ok(0)
}

/// "3" -> index 2; "all" -> every proposal.
fn chosen(list: &[Filter], which: &str) -> Result<Vec<usize>> {
    if which == "all" {
        return Ok((0..list.len()).collect());
    }
    let number: usize = which
        .parse()
        .map_err(|_| AppError::msg("Podaj numer z listy albo all."))?;
    if number == 0 || number > list.len() {
        return Err(AppError::msg(format!("Nie ma propozycji nr {number}.")));
    }
    Ok(vec![number - 1])
}

pub fn approve(paths: &Paths, which: &str) -> Result<i32> {
    let mut list = load(paths);
    for i in chosen(&list, which)? {
        if list[i].state == PROPOSED {
            list[i].state = APPROVED.into();
        }
    }
    save(paths, &list)?;
    print_count(&list, APPROVED, "Zatwierdzone, czekaja na utworzenie");
    Ok(0)
}

pub fn remove(paths: &Paths, which: &str) -> Result<i32> {
    let mut list = load(paths);
    let mut gone = chosen(&list, which)?;
    gone.sort_unstable_by(|a, b| b.cmp(a));
    for i in gone {
        list.remove(i);
    }
    save(paths, &list)?;
    println!("Usunieto. Zostalo propozycji: {}.", list.len());
    Ok(0)
}

/// The import file of the approved filters; Claude in Chrome uploads it in Gmail's settings.
pub fn write_file(paths: &Paths) -> Result<i32> {
    let approved: Vec<Filter> = load(paths).into_iter().filter(|f| f.state == APPROVED).collect();
    if approved.is_empty() {
        println!("Nie ma zatwierdzonych filtrow do utworzenia.");
        return Ok(3);
    }
    let path = file(paths, "filters.xml");
    write_text(&path, &filters::xml(&approved))?;
    println!("PLIK: {}", path.display());
    println!(
        "Filtrow w pliku: {}. Po imporcie w Gmailu: achaja gmail filters-done",
        approved.len()
    );
    Ok(0)
}

/// After the import: the approved filters are created.
pub fn done(paths: &Paths) -> Result<i32> {
    let mut list = load(paths);
    for filter in list.iter_mut().filter(|f| f.state == APPROVED) {
        filter.state = CREATED.into();
    }
    save(paths, &list)?;
    print_count(&list, CREATED, "Utworzone filtry");
    Ok(0)
}

fn print_count(list: &[Filter], state: &str, title: &str) {
    println!("{title}: {}.", list.iter().filter(|f| f.state == state).count());
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn invoices() -> Filter {
        Filter {
            label: "Faktury".into(),
            from: "@dostawca.pl".into(),
            ..Filter::default()
        }
    }

    #[test]
    fn proposed_approved_created() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let ask = Config::new(json!({}));
        propose(&paths, &ask, invoices()).unwrap();
        propose(&paths, &ask, invoices()).unwrap();
        assert_eq!(load(&paths).len(), 1);
        assert_eq!(write_file(&paths).unwrap(), 3);
        approve(&paths, "1").unwrap();
        assert_eq!(write_file(&paths).unwrap(), 0);
        done(&paths).unwrap();
        assert_eq!(load(&paths)[0].state, CREATED);
    }

    #[test]
    fn auto_approves_and_off_keeps_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        propose(&paths, &Config::new(json!({"gmail": {"filters": "off"}})), invoices()).unwrap();
        assert!(load(&paths).is_empty());
        propose(&paths, &Config::new(json!({"gmail": {"filters": "auto"}})), invoices()).unwrap();
        assert_eq!(load(&paths)[0].state, APPROVED);
        assert_eq!(mode(&Config::new(json!({"gmail": {"filters": "zle"}}))), "ask");
    }
}
