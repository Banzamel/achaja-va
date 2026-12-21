//! `achaja claude <command>`: the account, plan usage, sessions and tidying, by voice.

use clap::Subcommand;

use super::account::{account, usage};
use super::cleanup::{clean, delete_project, delete_session, storage};
use super::labels::{find_project, reset_text, window_label};
use super::sessions::{human, projects, projects_dir, sessions, size_of};
use crate::error::Result;
use crate::paths::Paths;

#[derive(Debug, Subcommand)]
pub enum ClaudeCmd {
    /// Zalogowane konto (e-mail, organizacja, plan)
    Account,
    /// Wykorzystanie limitow planu
    Usage,
    /// Konto + limity + miejsce, krotko (do powiedzenia)
    Summary,
    /// Zuzycie tokenow i szacowany koszt (dzis, 7 dni); --details: tabela per rodzaj, model i dzien
    Stats {
        #[arg(long)]
        details: bool,
    },
    /// Projekty z sesjami Claude
    Projects,
    /// Sesje projektu
    Sessions { project: String },
    /// Ile zajmuja foldery ~/.claude
    Storage,
    /// Usuwa zapis sesji
    DeleteSession { project: String, session: String },
    /// Usuwa wszystkie sesje projektu (pliki projektu zostaja)
    DeleteProject { project: String },
    /// Stare sesje i pliki pomocnicze; bez --apply tylko pokazuje
    Clean {
        #[arg(long, default_value_t = 30)]
        days: u64,
        #[arg(long)]
        apply: bool,
    },
}

fn date(ts: f64) -> String {
    chrono::DateTime::from_timestamp(ts as i64, 0)
        .map(|time| time.with_timezone(&chrono::Local).format("%d.%m.%Y %H:%M").to_string())
        .unwrap_or_default()
}

/// A few sentences to speak: account, usage, space.
pub fn summary(paths: &Paths) -> String {
    let account = account();
    let mut parts = Vec::new();
    if !account.email.is_empty() {
        let plan = if account.plan.is_empty() {
            String::new()
        } else {
            format!(", plan {}", account.plan)
        };
        parts.push(format!("Konto {}{plan}.", account.email));
    }
    match crate::runtime::block_on(usage(paths, false)) {
        Ok(windows) => {
            for window in windows {
                let reset = reset_text(window.resets_at.as_deref(), "pl", chrono::Local::now());
                let reset = if reset.is_empty() {
                    String::new()
                } else {
                    format!(", {reset}")
                };
                parts.push(format!(
                    "Limit {}: wykorzystane {} procent{reset}.",
                    window_label(&window.key, "pl"),
                    window.percent.round()
                ));
            }
        }
        Err(e) => parts.push(e.to_string()),
    }
    parts.push(format!(
        "Sesje Claude zajmują {} w {} projektach.",
        human(size_of(&projects_dir())),
        projects().len()
    ));
    parts.join(" ")
}

fn print_account() {
    let account = account();
    let or_dash = |text: &str| {
        if text.is_empty() {
            "-".to_string()
        } else {
            text.to_string()
        }
    };
    println!(
        "E-mail: {}
Nazwa: {}
Organizacja: {}
Plan: {}",
        or_dash(&account.email),
        or_dash(&account.name),
        or_dash(&account.org),
        or_dash(&account.plan)
    );
    println!("Zalogowane: {}", if account.logged_in { "tak" } else { "nie" });
}

fn print_usage(paths: &Paths) -> Result<()> {
    for window in crate::runtime::block_on(usage(paths, true))? {
        let reset = reset_text(window.resets_at.as_deref(), "pl", chrono::Local::now());
        println!("{}: {:.0}%  {reset}", window_label(&window.key, "pl"), window.percent);
    }
    Ok(())
}

fn print_stats(paths: &Paths, details: bool) {
    let stats = crate::tokens::stats::load(paths);
    let text = if details {
        crate::tokens::spoken::details(&stats)
    } else {
        crate::tokens::spoken::summary(&stats)
    };
    println!("{text}");
}

fn print_projects() {
    for project in projects() {
        println!(
            "{:>9}  {:>4} sesji  {}  {}   [{}]",
            human(project.size),
            project.sessions,
            date(project.last),
            project.path,
            project.id
        );
    }
}

fn print_sessions(paths: &Paths, project: &str) -> Result<()> {
    let project = find_project(project)?;
    for session in sessions(paths, &project.id) {
        let flag = if session.current {
            "BIEZACA ACHAI".to_string()
        } else if session.active {
            "AKTYWNA".into()
        } else if !session.agent.is_empty() {
            format!("agent {}", session.agent)
        } else {
            String::new()
        };
        println!(
            "{}  {}  {:>9}  {:>4} wiad.  {flag:13}  {}",
            session.id,
            date(session.mtime),
            human(session.size),
            session.messages,
            session.title
        );
    }
    Ok(())
}

fn print_clean(paths: &Paths, days: u64, apply: bool) {
    let (session_count, file_count, bytes) = clean(paths, days, apply);
    let verb = if apply {
        "Usunieto"
    } else {
        "Do usuniecia (dodaj --apply)"
    };
    println!(
        "{verb}: {session_count} sesji starszych niz {days} dni i {file_count} innych plikow - {}.",
        human(bytes)
    );
}

pub fn run(paths: &Paths, cmd: ClaudeCmd) -> Result<i32> {
    match cmd {
        ClaudeCmd::Account => print_account(),
        ClaudeCmd::Usage => print_usage(paths)?,
        ClaudeCmd::Summary => println!("{}", summary(paths)),
        ClaudeCmd::Stats { details } => print_stats(paths, details),
        ClaudeCmd::Projects => print_projects(),
        ClaudeCmd::Sessions { project } => print_sessions(paths, &project)?,
        ClaudeCmd::Storage => {
            for (name, size) in storage() {
                println!("{:>9}  {name}", human(size));
            }
        }
        ClaudeCmd::DeleteSession { project, session } => {
            let project = find_project(&project)?;
            println!(
                "Usunieto sesje {session} ({}).",
                human(delete_session(paths, &project.id, &session)?)
            );
        }
        ClaudeCmd::DeleteProject { project } => {
            let project = find_project(&project)?;
            let deleted = delete_project(paths, &project.id);
            println!(
                "Usunieto sesje projektu {} ({}). Pliki projektu zostaly.",
                project.path,
                human(deleted.freed)
            );
            if deleted.kept > 0 {
                println!(
                    "Zostawiono {} sesji w uzyciu (biezaca rozmowa lub praca w toku).",
                    deleted.kept
                );
            }
        }
        ClaudeCmd::Clean { days, apply } => print_clean(paths, days, apply),
    }
    Ok(0)
}
