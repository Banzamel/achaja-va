//! When a planned item runs: once (--in 30m, --at 15:30 or "2026-11-20 09:00") or repeatedly
//! ("daily 08:00", "weekdays 08:00", "weekly 4 16:00" with Monday = 0). Local time.

use chrono::{Datelike, Duration, Local, NaiveDateTime, TimeZone};

use crate::error::{AppError, Result};

pub const DAY_NAMES: [&str; 7] = ["pon", "wt", "sr", "czw", "pt", "sob", "nd"];

fn err(text: &str) -> AppError {
    AppError::msg(text)
}

pub fn hhmm(text: &str) -> Result<(u32, u32)> {
    let trimmed = text.trim();
    let (hour, minute) = trimmed
        .split_once([':', '.'])
        .ok_or_else(|| err(&format!("Godzina w formacie GG:MM (jest: '{text}').")))?;
    let two_digit_minutes = minute.len() == 2;
    let (hour, minute): (u32, u32) = (
        hour.parse().map_err(|_| err("Godzina w formacie GG:MM."))?,
        minute.parse().map_err(|_| err("Godzina w formacie GG:MM."))?,
    );
    if hour > 23 || minute > 59 || !two_digit_minutes {
        return Err(err(&format!("Godzina w formacie GG:MM (jest: '{text}').")));
    }
    Ok((hour, minute))
}

fn at(day: NaiveDateTime, hour: u32, minute: u32) -> NaiveDateTime {
    day.date().and_hms_opt(hour, minute, 0).unwrap_or(day)
}

/// The next time of a repeated item after `after`.
pub fn next_time(repeat: &str, after: NaiveDateTime) -> Result<NaiveDateTime> {
    let (kind, spec) = repeat.split_once(' ').unwrap_or((repeat, ""));
    if kind == "weekly" {
        let (day, clock) = spec.split_once(' ').unwrap_or((spec, ""));
        let day: i64 = day.parse().map_err(|_| err("Zly dzien tygodnia."))?;
        let (hour, minute) = hhmm(clock)?;
        let shift = (day - i64::from(after.weekday().num_days_from_monday())).rem_euclid(7);
        let candidate = at(after, hour, minute) + Duration::days(shift);
        return Ok(if candidate > after {
            candidate
        } else {
            candidate + Duration::days(7)
        });
    }
    let (hour, minute) = hhmm(spec)?;
    let mut candidate = at(after, hour, minute);
    let weekend = |time: NaiveDateTime| time.weekday().num_days_from_monday() > 4;
    while candidate <= after || (kind == "weekdays" && weekend(candidate)) {
        candidate += Duration::days(1);
    }
    Ok(candidate)
}

#[derive(Debug, Default, Clone)]
pub struct When {
    pub in_: Option<String>,
    pub at: Option<String>,
    pub daily: Option<String>,
    pub weekdays: Option<String>,
    pub weekly: Option<String>,
}

fn day_index(word: &str) -> Option<u32> {
    let key: String = word
        .to_lowercase()
        .replace('ś', "s")
        .replace('ą', "a")
        .replace('ę', "e")
        .chars()
        .take(3)
        .collect();
    let key = key.trim_end_matches('.');
    let table = [
        ("pon", 0),
        ("pn", 0),
        ("mon", 0),
        ("wt", 1),
        ("wto", 1),
        ("tue", 1),
        ("sr", 2),
        ("sro", 2),
        ("wed", 2),
        ("czw", 3),
        ("thu", 3),
        ("pt", 4),
        ("pia", 4),
        ("fri", 4),
        ("sob", 5),
        ("so", 5),
        ("sat", 5),
        ("nd", 6),
        ("nie", 6),
        ("ndz", 6),
        ("sun", 6),
    ];
    let find = |prefix: &str| table.iter().find(|(name, _)| *name == prefix).map(|(_, index)| *index);
    find(key).or_else(|| find(&key.chars().take(2).collect::<String>()))
}

/// `--in 1h30m`: from now.
fn in_time(spec: &str, now: NaiveDateTime) -> Result<NaiveDateTime> {
    let spec = spec.to_lowercase();
    let part = regex::Regex::new(r"(\d+)\s*([dhm])")?;
    let secs: i64 = part
        .captures_iter(&spec)
        .map(|caps| {
            let unit = match &caps[2] {
                "d" => 86_400,
                "h" => 3600,
                _ => 60,
            };
            caps[1].parse::<i64>().unwrap_or(0) * unit
        })
        .sum();
    let rest = regex::Regex::new(r"[\d\sdhm]")?.replace_all(&spec, "");
    if secs == 0 || !rest.is_empty() {
        return Err(err("--in w formacie 30m, 2h, 1d albo 1h30m."));
    }
    Ok(now + Duration::seconds(secs))
}

/// `--at 15:30` (today or tomorrow) or `--at "2026-11-20 09:00"`.
fn at_time(spec: &str, now: NaiveDateTime) -> Result<NaiveDateTime> {
    let spec = spec.trim();
    if regex::Regex::new(r"^\d{1,2}[:.]\d{2}$")?.is_match(spec) {
        let (hour, minute) = hhmm(spec)?;
        let candidate = at(now, hour, minute);
        return Ok(if candidate > now {
            candidate
        } else {
            candidate + Duration::days(1)
        });
    }
    NaiveDateTime::parse_from_str(&spec.replace('T', " "), "%Y-%m-%d %H:%M")
        .map_err(|_| err("--at w formacie GG:MM albo 'RRRR-MM-DD GG:MM'."))
}

/// The repeat rule of --daily, --weekdays or --weekly.
fn repeat_rule(when: &When) -> Result<String> {
    if let Some(clock) = &when.daily {
        let (hour, minute) = hhmm(clock)?;
        return Ok(format!("daily {hour:02}:{minute:02}"));
    }
    if let Some(clock) = &when.weekdays {
        let (hour, minute) = hhmm(clock)?;
        return Ok(format!("weekdays {hour:02}:{minute:02}"));
    }
    let Some(spec) = &when.weekly else {
        return Err(err("Podaj kiedy: --in, --at, --daily, --weekdays albo --weekly."));
    };
    let (day, clock) = spec.trim().split_once(' ').unwrap_or((spec.trim(), ""));
    let day = day_index(day).ok_or_else(|| err("--weekly 'pon 09:00' (pon wt sr czw pt sob nd)."))?;
    let (hour, minute) = hhmm(clock)?;
    Ok(format!("weekly {day} {hour:02}:{minute:02}"))
}

/// (first time, repeat rule or None).
pub fn parse_when(when: &When, now: NaiveDateTime) -> Result<(NaiveDateTime, Option<String>)> {
    if let Some(spec) = &when.in_ {
        return Ok((in_time(spec, now)?, None));
    }
    if let Some(spec) = &when.at {
        return Ok((at_time(spec, now)?, None));
    }
    let repeat = repeat_rule(when)?;
    Ok((next_time(&repeat, now)?, Some(repeat)))
}

pub fn describe_repeat(repeat: Option<&str>) -> String {
    let Some(repeat) = repeat else {
        return "jednorazowo".into();
    };
    let (kind, spec) = repeat.split_once(' ').unwrap_or((repeat, ""));
    match kind {
        "weekly" => {
            let (day, clock) = spec.split_once(' ').unwrap_or((spec, ""));
            let name = day.parse::<usize>().ok().and_then(|x| DAY_NAMES.get(x)).unwrap_or(&"?");
            format!("co tydzien ({name} {clock})")
        }
        "daily" => format!("codziennie o {spec}"),
        _ => format!("w dni robocze o {spec}"),
    }
}

pub fn to_ts(time: NaiveDateTime) -> f64 {
    Local
        .from_local_datetime(&time)
        .earliest()
        .map(|local| local.timestamp() as f64)
        .unwrap_or(0.0)
}

pub fn from_ts(ts: f64) -> NaiveDateTime {
    Local
        .timestamp_opt(ts as i64, 0)
        .earliest()
        .map(|local| local.naive_local())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").unwrap()
    }

    #[test]
    fn repeats() {
        // 2026-11-06 is a Friday
        assert_eq!(
            next_time("daily 08:00", time("2026-11-06 09:00")).unwrap(),
            time("2026-11-07 08:00")
        );
        assert_eq!(
            next_time("weekdays 08:00", time("2026-11-06 09:00")).unwrap(),
            time("2026-11-09 08:00")
        );
        assert_eq!(
            next_time("weekly 4 16:00", time("2026-11-06 15:00")).unwrap(),
            time("2026-11-06 16:00")
        );
        assert_eq!(
            next_time("weekly 4 16:00", time("2026-11-06 17:00")).unwrap(),
            time("2026-11-13 16:00")
        );
    }

    #[test]
    fn parses_when() {
        let now = time("2026-11-06 15:00");
        let parse = |fill: fn(&mut When)| {
            let mut when = When::default();
            fill(&mut when);
            parse_when(&when, now).unwrap()
        };
        assert_eq!(parse(|x| x.in_ = Some("1h30m".into())).0, time("2026-11-06 16:30"));
        assert_eq!(parse(|x| x.at = Some("14:00".into())).0, time("2026-11-07 14:00"));
        assert_eq!(
            parse(|x| x.weekly = Some("pt 16:00".into())).1.as_deref(),
            Some("weekly 4 16:00")
        );
        assert_eq!(
            parse(|x| x.weekly = Some("środa 9:30".into())).1.as_deref(),
            Some("weekly 2 09:30")
        );
        assert!(parse_when(
            &When {
                in_: Some("soon".into()),
                ..Default::default()
            },
            now
        )
        .is_err());
    }
}
