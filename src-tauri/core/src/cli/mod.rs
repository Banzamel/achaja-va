//! `Achaja.exe <command> ...`: one entry for every tool of the Achaja session (also through
//! data\achaja.cmd) and for the session hooks. Without a command the window starts instead.

mod console;
mod open;
mod small;

use clap::{Parser, Subcommand};

use crate::paths::paths;

pub const COMMANDS: &[&str] = &[
    "plan",
    "jobs",
    "mail",
    "gmail",
    "phone",
    "news",
    "bridge",
    "knowledge",
    "tasks",
    "ha",
    "agent",
    "claude",
    "backup",
    "update",
    "output",
    "speak",
    "busy",
    "open",
    "hook",
    "devices",
    "audio",
    "help",
    "--help",
    "-h",
];

#[derive(Debug, Parser)]
#[command(name = "achaja", version = crate::VERSION, about = "Achaja - narzedzia asystentki (bez polecenia: okno Achai)")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Debug, Subcommand)]
enum Cmd {
    /// Przypomnienia, polecenia o czasie i zadania w tle
    Plan {
        #[command(subcommand)]
        command: small::PlanCmd,
    },
    /// Wyniki zadan w tle
    Jobs {
        #[command(subcommand)]
        command: small::JobsCmd,
    },
    /// Poczta: raport, odczyt, odpowiedzi, przywracanie
    Mail {
        #[command(subcommand)]
        command: crate::mail::MailCmd,
    },
    /// Porzadki w Gmailu (konektor Claude)
    Gmail {
        #[command(subcommand)]
        command: crate::gmail::GmailCmd,
    },
    /// Wazna poczta na telefon
    Phone {
        #[command(subcommand)]
        command: crate::phone::PhoneCmd,
    },
    /// Baza wiedzy: strony Confluence i zadania z Jiry, zeby nie szukac dwa razy
    Knowledge {
        #[command(subcommand)]
        command: crate::knowledge::KnowledgeCmd,
    },
    /// Tablica moich zadan i ich stopien realizacji
    Tasks {
        #[command(subcommand)]
        command: crate::tasks::TasksCmd,
    },
    /// Nowosci z pracy: Jira i Slack
    News {
        #[command(subcommand)]
        command: crate::news::NewsCmd,
    },
    /// Most: rozmowa z innymi instancjami Achai przez wspolny folder
    Bridge {
        #[command(subcommand)]
        command: crate::bridge::BridgeCmd,
    },
    /// Home Assistant: stan, klimatyzacja, uslugi, obszary
    Ha {
        #[arg(long, global = false)]
        dry_run: bool,
        #[arg(long)]
        confirmed: bool,
        #[command(subcommand)]
        command: crate::homeassistant::HaCmd,
    },
    /// Agenci
    Agent {
        #[command(subcommand)]
        command: crate::agents::AgentCmd,
    },
    /// Konto, limity planu i sesje Claude Code
    Claude {
        #[command(subcommand)]
        command: crate::claude::cli::ClaudeCmd,
    },
    /// Kopie zapasowe
    Backup {
        #[command(subcommand)]
        command: crate::backup::BackupCmd,
    },
    /// Aktualizacje
    Update {
        #[command(subcommand)]
        command: crate::update::UpdateCmd,
    },
    /// Wyjscie glosu (sluchawki, glosnik)
    Output {
        #[command(subcommand)]
        command: Option<small::OutputCmd>,
    },
    /// Przeczytaj tekst na glos
    Speak {
        #[arg(long)]
        file: Option<String>,
        text: Vec<String>,
    },
    /// Hook sesji Claude Code (event, stop, gate, home-guard, tokens)
    #[command(hide = true)]
    Hook { name: String },
    /// Tryb zajety (np. rozmowa): on | off, bez argumentu - stan
    Busy { state: Option<String> },
    /// Otworz program, strone albo plik: open calc | open https://... | open C:\plik.pdf
    Open { target: Vec<String> },
    /// Mikrofony i wyjscia audio
    Devices,
    /// Mikrofon/glosnik dla jednego programu: audio <pid> input|output <nazwa|default>, albo audio list
    Audio { args: Vec<String> },
}

/// Runs a command when the first argument names one; None = start the window.
pub fn try_run(args: &[String]) -> Option<i32> {
    let first = args.get(1)?;
    if !COMMANDS.contains(&first.as_str()) {
        return None;
    }
    console::attach();
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error) => {
            let _ = error.print();
            return Some(if error.use_stderr() { 2 } else { 0 });
        }
    };
    let paths = paths();
    let _ = crate::paths::ensure_dirs(paths);
    let result = match cli.command {
        Cmd::Plan { command } => small::plan(paths, command),
        Cmd::Jobs { command } => small::jobs(paths, command),
        Cmd::Mail { command } => crate::mail::commands::run(paths, command),
        Cmd::Gmail { command } => crate::gmail::run(paths, command),
        Cmd::Phone { command } => crate::phone::cli(paths, command),
        Cmd::News { command } => crate::news::cli(paths, command),
        Cmd::Bridge { command } => crate::bridge::cli(paths, command),
        Cmd::Knowledge { command } => crate::knowledge::cli(paths, command),
        Cmd::Tasks { command } => crate::tasks::cli(paths, command),
        Cmd::Ha {
            dry_run,
            confirmed,
            command,
        } => crate::homeassistant::run(paths, command, dry_run, confirmed),
        Cmd::Agent { command } => crate::agents::cli(paths, command),
        Cmd::Claude { command } => crate::claude::cli::run(paths, command),
        Cmd::Backup { command } => crate::backup::run(paths, command),
        Cmd::Update { command } => crate::update::run(paths, command),
        Cmd::Output { command } => small::output(paths, command),
        Cmd::Speak { file, text } => small::speak(paths, file, text),
        Cmd::Hook { name } => Ok(crate::hooks::run(paths, &name)),
        Cmd::Busy { state } => small::busy(paths, state.as_deref()),
        Cmd::Open { target } => open::run(&target),
        Cmd::Devices => small::devices(),
        Cmd::Audio { args } => small::audio(&args),
    };
    Some(match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("BLAD: {error}");
            1
        }
    })
}
