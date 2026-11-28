//! The smaller commands: plan, jobs, output, speak, devices, audio.

use clap::Subcommand;

use crate::config;
use crate::error::{AppError, Result};
use crate::paths::Paths;
use crate::plan::{self, jobs, store, AddArgs};
use crate::voice::outputs;

#[derive(Debug, Subcommand)]
pub enum PlanCmd {
    /// Dodaje przypomnienie (--say), polecenie (--prompt) albo zadanie w tle (--job)
    Add(AddArgs),
    /// Co jest zaplanowane
    List,
    /// Usuwa pozycje (numer albo all)
    Remove { target: String },
    /// Zadanie w tle uruchom teraz
    Run { target: String },
    /// Wstrzymaj (numer albo czesc nazwy): bez opcji do wznowienia, --in 7d albo --at "2026-12-01 08:00"
    Pause {
        target: String,
        #[arg(long = "in")]
        in_: Option<String>,
        #[arg(long)]
        at: Option<String>,
    },
    /// Wznow wstrzymane zadanie
    Resume { target: String },
}

#[derive(Debug, Subcommand)]
pub enum JobsCmd {
    /// Ostatnie wyniki zadan
    List,
    /// Pelny ostatni wynik zadania
    Last { target: String },
    #[command(hide = true)]
    Exec { spec: String },
}

#[derive(Debug, Subcommand)]
pub enum OutputCmd {
    /// Przelacza wyjscie (na stale albo --once)
    Set {
        name: String,
        #[arg(long)]
        once: bool,
    },
    /// Powrot do domyslnego
    Reset,
    /// Glosniki Google Cast w sieci
    Discover,
}

/// `jobs list` shows this many latest results.
const HISTORY_SHOWN: usize = 20;
/// How long `output discover` listens for Google Cast speakers.
const DISCOVER_SECS: u64 = 8;

/// The moment of `plan pause --in/--at`; None pauses until resumed.
fn pause_until(in_: Option<String>, at: Option<String>) -> Result<Option<f64>> {
    if in_.is_none() && at.is_none() {
        return Ok(None);
    }
    let when = plan::schedule::When {
        in_,
        at,
        daily: None,
        weekdays: None,
        weekly: None,
    };
    let (first, _) = plan::schedule::parse_when(&when, chrono::Local::now().naive_local())?;
    Ok(Some(plan::schedule::to_ts(first)))
}

pub fn plan(paths: &Paths, command: PlanCmd) -> Result<i32> {
    match command {
        PlanCmd::Add(args) => plan::print_added(&plan::add(paths, &args)?),
        PlanCmd::List => {
            let items = store::items(paths);
            if items.is_empty() {
                println!("Nic nie jest zaplanowane.");
            }
            items.iter().for_each(|item| println!("{}", plan::describe(item)));
        }
        PlanCmd::Remove { target } => {
            let removed = store::remove(paths, &target);
            if removed > 0 {
                println!("Usunieto {removed}.");
            } else {
                println!("Nie ma zadania {target}.");
            }
        }
        PlanCmd::Pause { target, in_, at } => {
            let until = pause_until(in_, at)?;
            let name = plan::pause::pause(paths, &target, until)?;
            match until {
                Some(until) => println!(
                    "Wstrzymano „{name}” do {}.",
                    plan::schedule::from_ts(until).format("%d.%m %H:%M")
                ),
                None => println!("Wstrzymano „{name}” do wznowienia."),
            }
        }
        PlanCmd::Resume { target } => println!("Wznowiono „{}”.", plan::pause::resume(paths, &target)?),
        PlanCmd::Run { target } => {
            let item = store::find(paths, &target)
                .filter(|item| item.kind == "job")
                .ok_or_else(|| AppError::msg(format!("Nie ma zadania w tle {target}.")))?;
            println!(
                "Uruchomiono zadanie '{}' w tle: {}",
                item.name.clone().unwrap_or_default(),
                jobs::start(paths, &item)
            );
        }
    }
    Ok(0)
}

pub fn jobs(paths: &Paths, command: JobsCmd) -> Result<i32> {
    match command {
        JobsCmd::Exec { spec } => return Ok(jobs::execute(paths, std::path::Path::new(&spec))),
        JobsCmd::List => {
            for entry in jobs::history(paths).iter().take(HISTORY_SHOWN) {
                let when = plan::schedule::from_ts(entry["at"].as_f64().unwrap_or(0.0)).format("%d.%m %H:%M");
                let ok = if entry["ok"].as_bool().unwrap_or(false) {
                    "OK"
                } else {
                    "BLAD"
                };
                println!(
                    "{when}  [{}] {}  {ok}  {}",
                    entry["id"],
                    entry["name"].as_str().unwrap_or(""),
                    entry["voice"].as_str().unwrap_or("")
                );
            }
        }
        JobsCmd::Last { target } => {
            let history = jobs::history(paths);
            let wanted = target.to_lowercase();
            let hit = history.iter().find(|entry| {
                let name = entry["name"].as_str().unwrap_or("").to_lowercase();
                entry["id"].to_string() == target || name.contains(&wanted)
            });
            let text = hit
                .and_then(|entry| entry["id"].as_u64())
                .and_then(|id| jobs::last_report(paths, id));
            println!("{}", text.unwrap_or_else(|| "Brak wyniku.".into()));
        }
    }
    Ok(0)
}

/// One line of `output`: name, kind, the device or speaker and the aliases.
fn output_line(output: &outputs::Output) -> String {
    let target = if output.kind == "cast" {
        format!("{} ({})", output.cast_name, output.host)
    } else {
        output.device.clone()
    };
    let aliases = if output.aliases.is_empty() {
        String::new()
    } else {
        format!(" | aliasy: {}", output.aliases.join(", "))
    };
    format!("  {}: {} {target}{aliases}", output.name, output.kind)
}

pub fn output(paths: &Paths, command: Option<OutputCmd>) -> Result<i32> {
    let config = config::load(paths)?;
    let (list, default) = outputs::outputs(&config);
    match command {
        None => {
            println!(
                "Aktualne wyjscie: {} (domyslne: {default})",
                outputs::current(paths, &config).name
            );
            for output in &list {
                println!("{}", output_line(output));
            }
        }
        Some(OutputCmd::Set { name, once }) => {
            let output = outputs::find(&list, &name).ok_or_else(|| {
                AppError::msg(format!(
                    "Nie ma wyjscia '{name}'. Dostepne: {}",
                    list.iter().map(|x| x.name.as_str()).collect::<Vec<_>>().join(", ")
                ))
            })?;
            outputs::set(paths, &output.name, once);
            println!(
                "Wyjscie glosu: {}{}",
                output.name,
                if once { " (tylko nastepna wypowiedz)" } else { "" }
            );
        }
        Some(OutputCmd::Reset) => {
            outputs::reset(paths);
            println!("Wyjscie glosu: {default} (domyslne)");
        }
        Some(OutputCmd::Discover) => {
            for speaker in crate::cast::discover(DISCOVER_SECS) {
                println!("{} | {} | {}", speaker.name, speaker.model, speaker.host);
            }
        }
    }
    Ok(0)
}

pub fn speak(paths: &Paths, file: Option<String>, text: Vec<String>) -> Result<i32> {
    let text = match file {
        Some(file) => std::fs::read_to_string(file)?,
        None => text.join(" "),
    };
    crate::voice::speak::run(paths, &text)?;
    Ok(0)
}

pub fn devices() -> Result<i32> {
    let devices = crate::voice::devices::list();
    println!(
        "Mikrofony:\n  {}\nWyjscia:\n  {}",
        devices.input.join("\n  "),
        devices.output.join("\n  ")
    );
    Ok(0)
}

pub fn audio(args: &[String]) -> Result<i32> {
    match args {
        [command] if command == "list" => println!("{}", crate::audio_routing::list()),
        [pid, kind, wanted] if kind == "input" || kind == "output" => {
            let pid: u32 = pid.parse().map_err(|_| AppError::msg("Zly numer procesu."))?;
            println!("{}", crate::audio_routing::assign(pid, kind, wanted)?);
        }
        _ => {
            return Err(AppError::msg(
                "Uzycie: achaja audio <pid> input|output <nazwa|default>  albo  achaja audio list",
            ))
        }
    }
    Ok(0)
}

/// `achaja busy on|off`: Achaja keeps working but says nothing by itself (answers to the user's
/// own commands still are spoken).
pub fn busy(paths: &Paths, state: Option<&str>) -> Result<i32> {
    match state.map(str::to_lowercase).as_deref() {
        Some("on" | "tak" | "wlacz") => crate::voice::busy::set(paths, true),
        Some("off" | "nie" | "wylacz") => crate::voice::busy::set(paths, false),
        Some(other) => {
            return Err(crate::error::AppError::msg(format!(
                "Uzyj: achaja busy on | off (nie: {other})"
            )))
        }
        None => {}
    }
    let (on, auto, app) = crate::voice::busy::status(paths);
    let status = match (on, auto) {
        (true, true) => format!("Zajeta (rozmowa w {app}) - mowie tylko na polecenie."),
        (true, false) => "Zajeta - mowie tylko na polecenie.".to_string(),
        _ => "Nie zajeta - mowie normalnie.".to_string(),
    };
    println!("{status}");
    Ok(0)
}
