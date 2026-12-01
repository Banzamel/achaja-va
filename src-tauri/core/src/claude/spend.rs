//! Plans billed by money instead of time windows (an Enterprise seat with "$5.04 of $75.00 spent,
//! resets Jan 1"): the usage answer then carries a monthly limit in cents instead of the 5-hour and
//! 7-day windows. It becomes one more window, "monthly_spend", with the dollars beside the percent.

use chrono::{Datelike, Local, TimeZone};
use serde_json::Value;

use super::account::UsageWindow;

pub const KEY: &str = "monthly_spend";
const CENTS: f64 = 100.0;
const FULL: f64 = 100.0;

/// The monthly limit from any part of the answer that has one (Claude Code reads it from
/// "extra_usage"), unless it is turned off or zero.
pub fn monthly(raw: &Value) -> Option<UsageWindow> {
    let part = raw
        .as_object()?
        .values()
        .find(|part| part["monthly_limit"].as_f64().is_some_and(|limit| limit > 0.0))?;
    if part["is_enabled"].as_bool() == Some(false) {
        return None;
    }
    let limit = part["monthly_limit"].as_f64()? / CENTS;
    let spent = part["used_credits"].as_f64().unwrap_or(0.0) / CENTS;
    let percent = part["utilization"].as_f64().unwrap_or(spent / limit * FULL);
    Some(UsageWindow {
        key: KEY.into(),
        percent,
        resets_at: next_month(),
        spent: Some(spent),
        limit: Some(limit),
    })
}

/// The limit renews at the start of the next month (local midnight, as claude.ai shows it).
fn next_month() -> Option<String> {
    let today = Local::now().date_naive();
    let (year, month) = if today.month() == 12 {
        (today.year() + 1, 1)
    } else {
        (today.year(), today.month() + 1)
    };
    let first = chrono::NaiveDate::from_ymd_opt(year, month, 1)?.and_hms_opt(0, 0, 0)?;
    Local.from_local_datetime(&first).earliest().map(|at| at.to_rfc3339())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_the_monthly_limit() {
        let raw = json!({"five_hour": null, "extra_usage": {"is_enabled": true, "monthly_limit": 7500, "used_credits": 504, "utilization": 6.72}});
        let window = monthly(&raw).unwrap();
        assert_eq!(window.key, KEY);
        assert_eq!((window.spent, window.limit), (Some(5.04), Some(75.0)));
        assert_eq!(window.percent, 6.72);
        assert!(window.resets_at.is_some());
        let off = json!({"extra_usage": {"is_enabled": false, "monthly_limit": 7500, "used_credits": 0}});
        assert_eq!(monthly(&off), None);
        assert_eq!(monthly(&json!({"five_hour": {"utilization": 3.0}})), None);
    }
}
