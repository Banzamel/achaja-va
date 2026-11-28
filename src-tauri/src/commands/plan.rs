//! The Plan tab: what is scheduled, the details and last report of an item, run now, remove.

use std::sync::Arc;

use achaja_core::error::{AppError, Result};
use achaja_core::plan::{self, jobs, store};
use serde::Serialize;
use tauri::State;

use crate::host::AppState;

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
pub fn plan_items(st: State<'_, Arc<AppState>>) -> Vec<PlanRow> {
    store::items(&st.paths)
        .into_iter()
        .map(|i| PlanRow {
            id: i.id,
            label: i
                .name
                .clone()
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| i.text.clone()),
            kind: i.kind.clone(),
            next: i.next,
            repeat: i.repeat.is_some(),
            report_mtime: jobs::last_report_mtime(&st.paths, i.id),
            paused_until: i.paused_until,
            last: if i.kind == "job" {
                jobs::last_report(&st.paths, i.id)
                    .and_then(|r| {
                        r.lines()
                            .map(str::trim)
                            .find(|l| !l.is_empty())
                            .map(|l| achaja_core::text::truncate_chars(l, 140))
                    })
                    .unwrap_or_default()
            } else {
                String::new()
            },
        })
        .collect()
}

/// The description of an item and, for a job, its last report (None when it has not run).
#[tauri::command]
pub fn plan_detail(st: State<'_, Arc<AppState>>, id: u64) -> Option<(String, Option<String>)> {
    let item = store::find(&st.paths, &id.to_string())?;
    let report = (item.kind == "job")
        .then(|| jobs::last_report(&st.paths, item.id))
        .flatten();
    Some((plan::describe(&item), report))
}

#[tauri::command]
pub fn plan_remove(st: State<'_, Arc<AppState>>, id: u64) -> usize {
    store::remove(&st.paths, &id.to_string())
}

#[tauri::command]
pub fn plan_run(st: State<'_, Arc<AppState>>, id: u64) -> Result<String> {
    let item = store::find(&st.paths, &id.to_string())
        .filter(|i| i.kind == "job")
        .ok_or_else(|| AppError::msg("Nie ma takiego zadania w tle."))?;
    Ok(format!(
        "{}|{}",
        item.name.clone().unwrap_or_default(),
        jobs::start(&st.paths, &item)
    ))
}

/// The switch of an item in the Plan panel: paused until resumed, or running again.
#[tauri::command]
pub fn plan_pause(st: State<'_, Arc<AppState>>, id: u64, paused: bool) -> Result<()> {
    let target = id.to_string();
    if paused {
        plan::pause::pause(&st.paths, &target, None).map(|_| ())
    } else {
        plan::pause::resume(&st.paths, &target).map(|_| ())
    }
}
