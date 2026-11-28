//! Reminders, timed commands and background jobs (`achaja plan ...`).

pub mod job_claude;
pub mod jobs;
pub mod pause;
pub mod schedule;
pub mod store;

use clap::Args;

use schedule::{describe_repeat, from_ts, parse_when, to_ts, When};
use store::{kind_name, load, save, Item, ALLOW};

use crate::error::{AppError, Result};
use crate::paths::Paths;

pub const SCHEDULED: &str = crate::hooks::yes::SCHEDULED;
/// A job without --name is called by the start of its text.
pub(crate) const JOB_NAME_CHARS: usize = 40;

#[derive(Debug, Args, Default)]
pub struct AddArgs {
    #[arg(long)]
    pub say: Option<String>,
    #[arg(long)]
    pub prompt: Option<String>,
    #[arg(long)]
    pub job: Option<String>,
    #[arg(long)]
    pub name: Option<String>,
    #[arg(long)]
    pub rules: Option<String>,
    #[arg(long)]
    pub allow: Option<String>,
    #[arg(long = "in")]
    pub in_: Option<String>,
    #[arg(long)]
    pub at: Option<String>,
    #[arg(long)]
    pub daily: Option<String>,
    #[arg(long)]
    pub weekdays: Option<String>,
    #[arg(long)]
    pub weekly: Option<String>,
}

pub fn describe(item: &Item) -> String {
    let paused = match item.paused_until {
        Some(until) if until > 0.0 => format!("WSTRZYMANE do {} | ", from_ts(until).format("%d.%m %H:%M")),
        Some(_) => "WSTRZYMANE | ".to_string(),
        None => String::new(),
    };
    let mut line = paused
        + &format!(
            "[{}] {} | {} | {}: ",
            item.id,
            from_ts(item.next).format("%d.%m %H:%M"),
            describe_repeat(item.repeat.as_deref()),
            kind_name(&item.kind)
        );
    if item.kind != "job" {
        return line + &item.text;
    }
    line += &format!("{} - {}", item.name.clone().unwrap_or_default(), item.text);
    if let Some(rules) = item.rules.as_ref().filter(|x| !x.is_empty()) {
        line += &format!(" | zasady: {rules}");
    }
    if let Some(allow) = item.allow.as_ref().filter(|x| !x.is_empty()) {
        line += &format!(" | zgody: {}", allow.join(", "));
    }
    line
}

/// The one kind given (say, prompt or job) and its text.
fn kind_and_text(args: &AddArgs) -> Result<(&'static str, &String)> {
    let given: Vec<(&'static str, &String)> = [("say", &args.say), ("prompt", &args.prompt), ("job", &args.job)]
        .into_iter()
        .filter_map(|(kind, text)| text.as_ref().map(|text| (kind, text)))
        .collect();
    let [(kind, text)] = given.as_slice() else {
        return Err(AppError::msg(
            "Podaj jedno: --say (przypomnienie), --prompt (polecenie) albo --job (zadanie w tle).",
        ));
    };
    Ok((*kind, *text))
}

/// The permissions of --allow, sorted and checked against the ones a job may get.
fn allowed(args: &AddArgs) -> Result<Vec<String>> {
    let mut allow: Vec<String> = args
        .allow
        .as_deref()
        .unwrap_or("")
        .split(',')
        .map(|x| x.trim().to_lowercase())
        .filter(|x| !x.is_empty())
        .collect();
    allow.sort();
    allow.dedup();
    let unknown: Vec<&str> = allow
        .iter()
        .map(String::as_str)
        .filter(|x| !ALLOW.contains(x))
        .collect();
    if !unknown.is_empty() {
        return Err(AppError::msg(format!(
            "Nieznane zgody: {}. Dozwolone: {}.",
            unknown.join(", "),
            ALLOW.join(", ")
        )));
    }
    Ok(allow)
}

pub fn add(paths: &Paths, args: &AddArgs) -> Result<Item> {
    let (kind, text) = kind_and_text(args)?;
    let allow = allowed(args)?;
    if kind != "job" && (!allow.is_empty() || args.rules.is_some()) {
        return Err(AppError::msg("--rules i --allow sa tylko dla zadan w tle (--job)."));
    }

    let now = chrono::Local::now().naive_local();
    let when = When {
        in_: args.in_.clone(),
        at: args.at.clone(),
        daily: args.daily.clone(),
        weekdays: args.weekdays.clone(),
        weekly: args.weekly.clone(),
    };
    let (first, repeat) = parse_when(&when, now)?;
    if first <= now {
        return Err(AppError::msg("Ten termin juz minal."));
    }

    let mut plan = load(paths);
    let text = crate::text::squash(text);
    let mut item = Item {
        id: plan.next_id,
        kind: kind.to_string(),
        text: text.clone(),
        next: to_ts(first),
        repeat,
        name: None,
        rules: None,
        allow: None,
        paused_until: None,
    };
    if kind == "job" {
        let name = args
            .name
            .clone()
            .unwrap_or_else(|| crate::text::truncate_chars(&text, JOB_NAME_CHARS));
        item.name = Some(name.trim().to_string());
        item.rules = Some(args.rules.clone().unwrap_or_default().trim().to_string());
        item.allow = Some(allow);
    }
    plan.next_id = item.id + 1;
    plan.items.push(item.clone());
    save(paths, &plan);
    Ok(item)
}

pub fn print_added(item: &Item) {
    let extra = item
        .allow
        .as_ref()
        .filter(|allow| !allow.is_empty())
        .map(|allow| format!(" | zgody: {}", allow.join(", ")))
        .unwrap_or_default();
    println!(
        "Zaplanowano [{}] {} ({}): {} - {}{extra}",
        item.id,
        from_ts(item.next).format("%d.%m %H:%M"),
        describe_repeat(item.repeat.as_deref()),
        kind_name(&item.kind),
        item.name.clone().unwrap_or_else(|| item.text.clone())
    );
}
