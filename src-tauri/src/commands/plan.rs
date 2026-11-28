//! The Plan tab: what is scheduled, the details and last report of an item, run now, remove.

use std::sync::Arc;

use achaja_core::error::{AppError, Result};
use achaja_core::paths::Paths;
use achaja_core::plan::{self, jobs, store};
use serde::Serialize;
use tauri::State;

use crate::host::AppState;

/// The Plan panel shows one line of a report.
const HEADLINE_CHARS: usize = 140;

#[derive(Serialize)]
pub struct PlanRow {
    id: u64,
    kind: String,
    label: String,
    next: f64,
    repeat: bool,
    report_mtime: f64,
    /// Paused: 0 = until resumed, a timestamp = until then.
    paused_until: Option<f64>,
    /// The first line of the job's last report (empty when it has not run).
    last: String,
}

#[tauri::command]
pub fn plan_items(app_state: State<'_, Arc<AppState>>) -> Vec<PlanRow> {
    store::items(&app_state.paths)
        .into_iter()
        .map(|item| PlanRow {
            id: item.id,
            label: item
                .name
                .clone()
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| item.text.clone()),
            kind: item.kind.clone(),
            next: item.next,
            repeat: item.repeat.is_some(),
            report_mtime: jobs::last_report_mtime(&app_state.paths, item.id),
            paused_until: item.paused_until,
            last: if item.kind == "job" {
                report_headline(&app_state.paths, item.id)
            } else {
                String::new()
            },
        })
        .collect()
}

/// The first line of a job's last report (empty when it has not run).
fn report_headline(paths: &Paths, id: u64) -> String {
    jobs::last_report(paths, id)
        .and_then(|report| {
            report
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
                .map(|line| achaja_core::text::truncate_chars(line, HEADLINE_CHARS))
        })
        .unwrap_or_default()
}

/// The description of an item and, for a job, its last report (None when it has not run).
#[tauri::command]
pub fn plan_detail(app_state: State<'_, Arc<AppState>>, id: u64) -> Option<(String, Option<String>)> {
    let item = store::find(&app_state.paths, &id.to_string())?;
    let report = (item.kind == "job")
        .then(|| jobs::last_report(&app_state.paths, item.id))
        .flatten();
    Some((plan::describe(&item), report))
}

#[tauri::command]
pub fn plan_remove(app_state: State<'_, Arc<AppState>>, id: u64) -> usize {
    store::remove(&app_state.paths, &id.to_string())
}

#[tauri::command]
pub fn plan_run(app_state: State<'_, Arc<AppState>>, id: u64) -> Result<String> {
    let item = store::find(&app_state.paths, &id.to_string())
        .filter(|item| item.kind == "job")
        .ok_or_else(|| AppError::msg("Nie ma takiego zadania w tle."))?;
    Ok(format!(
        "{}|{}",
        item.name.clone().unwrap_or_default(),
        jobs::start(&app_state.paths, &item)
    ))
}

/// The switch of an item in the Plan panel: paused until resumed, or running again.
#[tauri::command]
pub fn plan_pause(app_state: State<'_, Arc<AppState>>, id: u64, paused: bool) -> Result<()> {
    let target = id.to_string();
    if paused {
        plan::pause::pause(&app_state.paths, &target, None).map(|_| ())
    } else {
        plan::pause::resume(&app_state.paths, &target).map(|_| ())
    }
}
