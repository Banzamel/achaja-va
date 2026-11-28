//! Pausing a plan item without removing it (holidays, a week off the lunch order): until a given
//! moment or until resumed. A paused repeating item skips its runs (its next time moves on); a
//! paused one-off waits. Items are found by number or by a part of their name.

use crate::error::{AppError, Result};
use crate::json::now;
use crate::paths::Paths;

use super::store::{load, save, Item};

/// `paused_until`: 0 = until resumed, a timestamp = until then.
pub fn paused_at(item: &Item, at: f64) -> bool {
    item.paused_until.is_some_and(|until| until == 0.0 || until > at)
}

/// The item a word points at: its number, or the only one whose name or text contains it.
pub fn resolve(items: &[Item], target: &str) -> Result<u64> {
    let wanted = target.trim().to_lowercase();
    if let Some(item) = items.iter().find(|item| item.id.to_string() == wanted) {
        return Ok(item.id);
    }
    let hits: Vec<&Item> = items
        .iter()
        .filter(|item| {
            item.name
                .as_deref()
                .unwrap_or(&item.text)
                .to_lowercase()
                .contains(&wanted)
                || item.text.to_lowercase().contains(&wanted)
        })
        .collect();
    match hits.as_slice() {
        [one] => Ok(one.id),
        [] => Err(AppError::msg(format!(
            "Nie ma zadania „{target}” (achaja plan list pokazuje numery)."
        ))),
        _ => Err(AppError::msg(format!(
            "„{target}” pasuje do kilku zadań - podaj numer (achaja plan list)."
        ))),
    }
}

/// Pauses until `until` (None = until resumed); returns the item's name.
pub fn pause(paths: &Paths, target: &str, until: Option<f64>) -> Result<String> {
    let mut plan = load(paths);
    let id = resolve(&plan.items, target)?;
    let item = plan
        .items
        .iter_mut()
        .find(|item| item.id == id)
        .ok_or_else(|| AppError::msg("Nie ma takiego zadania."))?;
    item.paused_until = Some(until.filter(|until| *until > now()).unwrap_or(0.0));
    let name = item.name.clone().unwrap_or_else(|| item.text.clone());
    save(paths, &plan);
    Ok(name)
}

pub fn resume(paths: &Paths, target: &str) -> Result<String> {
    let mut plan = load(paths);
    let id = resolve(&plan.items, target)?;
    let item = plan
        .items
        .iter_mut()
        .find(|item| item.id == id)
        .ok_or_else(|| AppError::msg("Nie ma takiego zadania."))?;
    item.paused_until = None;
    let name = item.name.clone().unwrap_or_else(|| item.text.clone());
    save(paths, &plan);
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::store::{take_due, Plan};

    fn job(id: u64, name: &str, next: f64) -> Item {
        Item {
            id,
            kind: "job".into(),
            text: "t".into(),
            next,
            repeat: Some("daily 09:45".into()),
            name: Some(name.into()),
            rules: None,
            allow: None,
            paused_until: None,
        }
    }

    #[test]
    fn paused_items_skip_their_runs_and_come_back() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let at = now();
        save(
            &paths,
            &Plan {
                items: vec![job(1, "Obiad ze Slacka", at - 10.0), job(2, "Garaż", at - 10.0)],
                next_id: 3,
            },
        );
        assert!(resolve(&load(&paths).items, "zadanie").is_err());
        assert_eq!(pause(&paths, "obiad", None).unwrap(), "Obiad ze Slacka");
        let due = take_due(&paths, &["job"], Some(at));
        assert_eq!(
            due.iter().map(|due| due.item.id).collect::<Vec<_>>(),
            [2],
            "the paused one does not run"
        );
        assert!(
            load(&paths).items.iter().find(|item| item.id == 1).unwrap().next > at,
            "but its next time moves on"
        );
        resume(&paths, "1").unwrap();
        assert!(load(&paths).items.iter().all(|item| item.paused_until.is_none()));
        assert!(paused_at(
            &Item {
                paused_until: Some(at + 60.0),
                ..job(3, "x", at)
            },
            at
        ));
        assert!(!paused_at(
            &Item {
                paused_until: Some(at - 60.0),
                ..job(3, "x", at)
            },
            at
        ));
    }
}
