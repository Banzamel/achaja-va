//! Backups of Achaja's settings and data (`achaja backup ...`): config.json (mail passwords
//! included!), .mcp.json, the local Claude settings and rules, the knowledge base (knowledge\) and
//! state\ without the speech cache, zipped into backup.folder (default <install>\backups), the newest backup.keep kept.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use clap::Subcommand;
use serde_json::json;

use crate::config;
use crate::error::{AppError, Result};
use crate::json::{mtime, now, read_value, write_json};
use crate::paths::Paths;

const FILES: &[&str] = &[
    "config.json",
    ".mcp.json",
    ".claude/settings.local.json",
    ".claude/CLAUDE.local.md",
];
/// Folders of the data folder that are copied whole.
const DIRS: &[&str] = &["state", "knowledge"];
const SKIP_DIRS: &[&str] = &["tts_cache", "__pycache__", "scan"];
const SKIP_SUFFIX: &[&str] = &[".mp3", ".wav", ".pid", ".tmp"];

#[derive(Debug, Subcommand)]
pub enum BackupCmd {
    /// Kopia teraz
    Create,
    /// Kopie od najnowszej
    List,
    /// Kopia, jesli ostatnia jest starsza niz backup.every_hours
    Auto,
    /// Przywraca kopie (najpierw kopia obecnego stanu)
    Restore { file: String },
    /// Sciezka folderu kopii
    Folder,
}

pub struct Settings {
    pub folder: PathBuf,
    pub keep: usize,
    pub every_hours: f64,
    pub auto: bool,
}

pub fn settings(paths: &Paths) -> Settings {
    let config = config::load_or_default(paths);
    let folder = config.str_or("backup.folder", "");
    Settings {
        folder: if folder.is_empty() {
            paths.home.join("backups")
        } else {
            PathBuf::from(folder)
        },
        keep: config.f64_or("backup.keep", 10.0) as usize,
        every_hours: config.f64_or("backup.every_hours", 24.0),
        auto: config.bool_or("backup.auto", true),
    }
}

fn members(paths: &Paths) -> Vec<(PathBuf, String)> {
    let mut out: Vec<(PathBuf, String)> = FILES
        .iter()
        .map(|rel| (paths.data.join(rel), rel.to_string()))
        .filter(|(path, _)| path.is_file())
        .collect();
    fn walk(dir: &Path, rel: &str, out: &mut Vec<(PathBuf, String)>) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let child = format!("{rel}/{name}");
            if entry.path().is_dir() {
                if !SKIP_DIRS.contains(&name.as_str()) {
                    walk(&entry.path(), &child, out);
                }
            } else if !SKIP_SUFFIX.iter().any(|suffix| name.ends_with(suffix)) {
                out.push((entry.path(), child));
            }
        }
    }
    for name in DIRS {
        walk(&paths.data.join(name), name, &mut out);
    }
    out
}

pub fn backups(paths: &Paths) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = std::fs::read_dir(settings(paths).folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy())
                .is_some_and(|name| name.starts_with("Achaja-") && name.ends_with(".zip"))
        })
        .collect();
    list.sort_by(|a, b| mtime(b).total_cmp(&mtime(a)));
    list
}

pub fn create(paths: &Paths, note: &str) -> Result<(PathBuf, usize)> {
    let settings = settings(paths);
    std::fs::create_dir_all(&settings.folder)?;
    let suffix = if note.is_empty() {
        String::new()
    } else {
        format!("-{note}")
    };
    let name = settings.folder.join(format!(
        "Achaja-{}{suffix}.zip",
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    ));
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&name)?);
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut count = 0;
    for (path, rel) in members(paths) {
        let Ok(bytes) = std::fs::read(&path) else { continue }; // a file locked by another process
        zip.start_file(rel, options)?;
        zip.write_all(&bytes)?;
        count += 1;
    }
    zip.finish()?;
    write_json(
        &paths.state_file("backup.json"),
        &json!({"at": now(), "file": name.to_string_lossy()}),
    )?;
    for old in backups(paths).into_iter().skip(settings.keep) {
        let _ = std::fs::remove_file(old);
    }
    Ok((name, count))
}

pub fn due(paths: &Paths) -> bool {
    let settings = settings(paths);
    settings.auto
        && now()
            - read_value(&paths.state_file("backup.json"))["at"]
                .as_f64()
                .unwrap_or(0.0)
            >= settings.every_hours * 3600.0
}

pub fn restore(paths: &Paths, file: &str) -> Result<(PathBuf, PathBuf)> {
    let given = PathBuf::from(file);
    let path = if given.is_file() {
        given
    } else {
        let stem = given
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        backups(paths)
            .into_iter()
            .find(|backup| {
                backup
                    .file_stem()
                    .map(|own| own.to_string_lossy() == stem)
                    .unwrap_or(false)
            })
            .ok_or_else(|| AppError::msg(format!("Nie ma kopii {file}.")))?
    };
    let (safety, _) = create(paths, "przed-przywroceniem")?;
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&path)?)?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let name = entry.name().replace('\\', "/");
        // a zip with "..\" never leaves the data folder; only Achaja's own files come back
        let ours =
            FILES.contains(&name.as_str()) || name.split_once('/').is_some_and(|(folder, _)| DIRS.contains(&folder));
        if name.split('/').any(|part| part == ".." || part.contains(':')) || !ours {
            continue;
        }
        let target = paths.data.join(&name);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        std::fs::write(target, bytes)?;
    }
    Ok((path, safety))
}

pub fn run(paths: &Paths, cmd: BackupCmd) -> Result<i32> {
    let name = |path: &Path| {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    match cmd {
        BackupCmd::Create => {
            let (file, count) = create(paths, "")?;
            println!("Kopia zapisana: {} ({count} plikow).", file.display());
        }
        BackupCmd::Auto if due(paths) => {
            let (file, count) = create(paths, "")?;
            println!("Kopia zapisana: {} ({count} plikow).", file.display());
        }
        BackupCmd::Auto => println!("Ostatnia kopia jest aktualna."),
        BackupCmd::List => {
            let list = backups(paths);
            if list.is_empty() {
                println!("Brak kopii.");
            }
            for backup in list {
                let size = std::fs::metadata(&backup).map(|meta| meta.len() / 1024).unwrap_or(0);
                println!(
                    "{}  {size} KB  {}",
                    crate::plan::schedule::from_ts(mtime(&backup)).format("%d.%m.%Y %H:%M"),
                    name(&backup)
                );
            }
        }
        BackupCmd::Folder => println!("{}", settings(paths).folder.display()),
        BackupCmd::Restore { file } => {
            let (restored, safety) = restore(paths, &file)?;
            println!(
                "Przywrocono {}. Poprzedni stan zapisalam w {}. Uruchom Achaje ponownie.",
                name(&restored),
                name(&safety)
            );
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_restores() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(&dir.path().join("data"), dir.path());
        std::fs::create_dir_all(paths.state().join("tts_cache")).unwrap();
        std::fs::write(paths.data.join("config.json"), "{\"backup\": {\"folder\": \"\"}}").unwrap();
        std::fs::write(paths.state_file("plan.json"), "{}").unwrap();
        std::fs::write(paths.state().join("tts_cache").join("a.mp3"), "x").unwrap();
        let known = paths.data.join("knowledge").join("jira").join("ABC-1.json");
        std::fs::create_dir_all(known.parent().unwrap()).unwrap();
        std::fs::write(&known, "{}").unwrap();
        let (zip, count) = create(&paths, "").unwrap();
        assert_eq!(count, 3);
        std::fs::write(paths.state_file("plan.json"), "changed").unwrap();
        std::fs::remove_file(&known).unwrap();
        restore(&paths, &zip.to_string_lossy()).unwrap();
        assert!(known.is_file());
        assert_eq!(std::fs::read_to_string(paths.state_file("plan.json")).unwrap(), "{}");
    }
}
