//! Statistics of the ledger for the Claude tab and `achaja claude stats`: today and the last 7
//! days (commands, errors, tokens, estimated cost, response time), the split by kind and by
//! model (with the session's effort, to compare e.g. sonnet+low with opus+medium), a daily
//! trend of 14 days and the most expensive sessions, jobs and agents of the week.

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, Local, NaiveDate, TimeZone};
use serde::Serialize;

use super::ledger::{self, Entry};
use super::price::Prices;
use super::Tokens;
use crate::paths::Paths;

pub const TREND_DAYS: i64 = 14;
const WEEK_DAYS: i64 = 7;
const TOP_COUNT: usize = 5;
const P90: f64 = 0.9;

#[derive(Debug, Default, Serialize)]
pub struct Totals {
    pub count: u64,
    pub errors: u64,
    pub tokens: Tokens,
    pub cost: f64,
    pub avg_ms: u64,
    pub p90_ms: u64,
}

#[derive(Debug, Serialize)]
pub struct Row {
    pub key: String,
    pub count: u64,
    pub errors: u64,
    pub tokens: u64,
    pub cost: f64,
    pub avg_ms: u64,
}

#[derive(Debug, Serialize)]
pub struct Day {
    pub date: String,
    pub count: u64,
    pub tokens: u64,
    pub cost: f64,
}

#[derive(Debug, Serialize)]
pub struct Top {
    pub kind: String,
    pub name: String,
    pub session: String,
    pub last: f64,
    pub count: u64,
    pub tokens: u64,
    pub cost: f64,
}

#[derive(Debug, Default, Serialize)]
pub struct Stats {
    pub today: Totals,
    pub week: Totals,
    pub kinds: Vec<Row>,
    pub models: Vec<Row>,
    pub days: Vec<Day>,
    pub top: Vec<Top>,
    pub retries: u64,
}

pub fn day_of(at: f64) -> NaiveDate {
    Local
        .timestamp_opt(at as i64, 0)
        .single()
        .map(|time| time.date_naive())
        .unwrap_or_default()
}

fn cost(entry: &Entry, prices: &Prices) -> f64 {
    entry
        .models
        .iter()
        .map(|(model, tokens)| prices.cost(model, tokens))
        .sum()
}

fn totals(list: &[&Entry], prices: &Prices) -> Totals {
    let mut totals = Totals {
        count: list.len() as u64,
        ..Default::default()
    };
    let mut times: Vec<u64> = Vec::new();
    for entry in list {
        totals.errors += u64::from(!entry.ok);
        totals.tokens.add(&entry.tokens());
        totals.cost += cost(entry, prices);
        if entry.ms > 0 {
            times.push(entry.ms);
        }
    }
    times.sort_unstable();
    if !times.is_empty() {
        totals.avg_ms = times.iter().sum::<u64>() / times.len() as u64;
        let rank = ((times.len() as f64 * P90).ceil() as usize).clamp(1, times.len());
        totals.p90_ms = times[rank - 1];
    }
    totals
}

fn rows(list: &[&Entry], prices: &Prices, key: impl Fn(&Entry) -> String) -> Vec<Row> {
    let mut groups: BTreeMap<String, Vec<&Entry>> = BTreeMap::new();
    for &entry in list {
        groups.entry(key(entry)).or_default().push(entry);
    }
    let mut out: Vec<Row> = groups
        .into_iter()
        .map(|(key, group)| {
            let totals = totals(&group, prices);
            Row {
                key,
                count: totals.count,
                errors: totals.errors,
                tokens: totals.tokens.total(),
                cost: totals.cost,
                avg_ms: totals.avg_ms,
            }
        })
        .collect();
    out.sort_by(|a, b| b.cost.total_cmp(&a.cost).then(b.count.cmp(&a.count)));
    out
}

fn model_key(entry: &Entry) -> String {
    let model = entry.main_model();
    if entry.effort.is_empty() {
        model.to_string()
    } else {
        format!("{model} · {}", entry.effort)
    }
}

fn top(list: &[&Entry], prices: &Prices) -> Vec<Top> {
    let mut groups: BTreeMap<(String, String), Top> = BTreeMap::new();
    for entry in list {
        let id = if entry.session.is_empty() {
            entry.name.clone()
        } else {
            entry.session.clone()
        };
        let top = groups.entry((entry.kind.clone(), id)).or_insert_with(|| Top {
            kind: entry.kind.clone(),
            name: entry.name.clone(),
            session: entry.session.clone(),
            last: 0.0,
            count: 0,
            tokens: 0,
            cost: 0.0,
        });
        top.last = top.last.max(entry.at);
        top.count += 1;
        top.tokens += entry.tokens().total();
        top.cost += cost(entry, prices);
    }
    let mut out: Vec<Top> = groups.into_values().collect();
    out.sort_by(|a, b| b.cost.total_cmp(&a.cost).then(b.tokens.cmp(&a.tokens)));
    out.truncate(TOP_COUNT);
    out
}

/// One row of the daily trend per day of the last TREND_DAYS, oldest first.
fn trend(entries: &[Entry], prices: &Prices, today: NaiveDate) -> Vec<Day> {
    (0..TREND_DAYS)
        .rev()
        .map(|back| {
            let date = today - Duration::days(back);
            let of_day: Vec<&Entry> = entries.iter().filter(|entry| day_of(entry.at) == date).collect();
            let totals = totals(&of_day, prices);
            Day {
                date: date.format("%Y-%m-%d").to_string(),
                count: totals.count,
                tokens: totals.tokens.total(),
                cost: totals.cost,
            }
        })
        .collect()
}

pub fn build(entries: &[Entry], prices: &Prices, now: DateTime<Local>) -> Stats {
    let today = now.date_naive();
    let week_start = today - Duration::days(WEEK_DAYS - 1);
    let in_week: Vec<&Entry> = entries.iter().filter(|entry| day_of(entry.at) >= week_start).collect();
    let in_today: Vec<&Entry> = in_week
        .iter()
        .copied()
        .filter(|entry| day_of(entry.at) == today)
        .collect();
    Stats {
        today: totals(&in_today, prices),
        week: totals(&in_week, prices),
        kinds: rows(&in_week, prices, |entry| entry.kind.clone()),
        models: rows(&in_week, prices, model_key),
        days: trend(entries, prices, today),
        top: top(&in_week, prices),
        retries: in_week.iter().map(|entry| entry.retries).sum(),
    }
}

/// The statistics of the ledger with the prices from config.json.
pub fn load(paths: &Paths) -> Stats {
    let since = (Local::now() - Duration::days(TREND_DAYS + 1)).timestamp() as f64;
    let prices = Prices::from_config(&crate::config::load_or_default(paths));
    build(&ledger::read(paths, since), &prices, Local::now())
}

/// The estimated cost of today's work (the daily cost limit).
pub fn cost_today(paths: &Paths) -> f64 {
    let start = Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|midnight| Local.from_local_datetime(&midnight).single())
        .map(|midnight| midnight.timestamp() as f64)
        .unwrap_or(0.0);
    let prices = Prices::from_config(&crate::config::load_or_default(paths));
    ledger::read(paths, start)
        .iter()
        .map(|entry| cost(entry, &prices))
        .sum()
}

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
