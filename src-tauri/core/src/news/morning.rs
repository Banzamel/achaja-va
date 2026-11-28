//! The morning review: an ordinary background job of the plan (so it shows in the Plan tab, can
//! be run at once and has the jobs' time and budget limits), kept in step with the settings -
//! added, moved to the new hour or removed when they are saved. Read-only: the job has no
//! permissions, so the gate stops anything that would send or change.

use serde_json::json;

use crate::json::{read_json, write_json};
use crate::paths::Paths;
use crate::plan::{self, AddArgs};
use crate::settings::news_form::NewsForm;

pub const NAME: &str = "Poranny przegląd pracy";

fn text(channels: &[String]) -> String {
    let important = if channels.is_empty() {
        "kanałach, na których toczy się moja praca".to_string()
    } else {
        channels.iter().map(|c| format!("#{c}")).collect::<Vec<_>>().join(", ")
    };
    format!(
        "Poranny przegląd pracy, tylko do odczytu. 1) Jira (konektor Atlassian): moje otwarte zadania (assignee = currentUser() AND statusCategory != Done), co się w nich zmieniło od wczoraj rana, terminy na dziś i jutro, blokery. 2) Confluence: strony zmienione od wczoraj, które utworzyłem, obserwuję albo w których mnie wspomniano. 3) Slack: nieodpowiedziane wiadomości prywatne i wzmianki od wczoraj po południu oraz ważne decyzje na {important}. Źródło bez połączonego konektora pomiń jednym zdaniem. Raport: krótkie punkty dla każdego źródła, najpilniejsze na górze. [GŁOS]: dwa, trzy zdania - ile zadań, co najpilniejsze, kto czeka na odpowiedź."
    )
}

fn file(paths: &Paths) -> std::path::PathBuf {
    paths.state().join("news").join("morning.json")
}

pub fn ours(paths: &Paths) -> Vec<plan::store::Item> {
    plan::store::items(paths)
        .into_iter()
        .filter(|item| item.kind == "job" && item.name.as_deref() == Some(NAME))
        .collect()
}

/// `achaja news morning 07:30 | off`: the hour in config.json, and the job follows it.
pub fn set(paths: &Paths, at: &str) -> crate::error::Result<()> {
    let off = matches!(at.trim().to_lowercase().as_str(), "off" | "wylacz" | "nie");
    if !off {
        crate::plan::schedule::hhmm(at)?;
    }
    let mut raw = crate::config::load_raw(paths)?;
    raw["news"]["morning"] = json!(!off);
    if !off {
        raw["news"]["morning_at"] = json!(at.trim());
    }
    crate::config::save_raw(paths, &raw)?;
    let form = crate::settings::news_form::load(&crate::config::Config::new(raw));
    sync(paths, &form);
    if off {
        println!("Poranny przeglad wylaczony.");
    } else {
        println!("Poranny przeglad codziennie o {}.", form.morning_at);
    }
    Ok(())
}

/// Called after the settings are saved.
pub fn sync(paths: &Paths, form: &NewsForm) {
    let synced: serde_json::Value = read_json(&file(paths), json!({}));
    let channels = crate::settings::news_form::channels(&form.slack_channels);
    let wanted = json!({"at": form.morning_at.trim(), "channels": channels});
    let existing = ours(paths);
    if form.morning && !existing.is_empty() && synced["wanted"] == wanted {
        return;
    }
    for item in &existing {
        plan::store::remove(paths, &item.id.to_string());
    }
    if !form.morning {
        let _ = write_json(&file(paths), &json!({}));
        return;
    }
    let args = AddArgs {
        job: Some(text(&channels)),
        name: Some(NAME.into()),
        rules: Some("Tylko odczyt: niczego nie wysyłaj, nie komentuj, nie zmieniaj statusów ani stron.".into()),
        daily: Some(form.morning_at.trim().to_string()),
        ..AddArgs::default()
    };
    if plan::add(paths, &args).is_ok() {
        let _ = write_json(&file(paths), &json!({"wanted": wanted}));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_job_follows_the_settings() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let mut form = NewsForm {
            morning: true,
            morning_at: "07:30".into(),
            ..NewsForm::default()
        };
        sync(&paths, &form);
        sync(&paths, &form);
        assert_eq!(ours(&paths).len(), 1);
        form.morning_at = "09:00".into();
        sync(&paths, &form);
        assert_eq!(ours(&paths).len(), 1);
        form.morning = false;
        sync(&paths, &form);
        assert!(ours(&paths).is_empty());
        assert!(text(&["dev".into()]).contains("#dev"));
    }
}
