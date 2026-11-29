//! The data folder as the Claude workspace of the Achaja session: Achaja's rules and skills
//! (refreshed from the program on every start), .claude\settings.json with the hooks pointing
//! at this Achaja.exe, achaja.cmd (the tools as one short command), and the folder marked as
//! trusted in Claude Code (otherwise the hidden session would ask about .mcp.json at start).

use std::path::Path;

use serde_json::Value;

use crate::config::Config;
use crate::error::Result;
use crate::json::{read_text, read_value, write_json, write_text};
use crate::paths::Paths;

/// The rules call the tools as `.\achaja.cmd` (PowerShell); the shell on macOS wants `./`.
const WINDOWS_CALL: &str = ".\\achaja.cmd";
const UNIX_CALL: &str = "./achaja.cmd";

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)?.flatten() {
            copy_tree(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else if from.is_file() && !cfg!(windows) && from.extension().is_some_and(|ext| ext == "md") {
        let text = std::fs::read_to_string(from)?;
        std::fs::write(to, text.replace(WINDOWS_CALL, UNIX_CALL))?;
    } else if from.is_file() {
        std::fs::copy(from, to)?;
    }
    Ok(())
}

/// achaja.cmd: the one short command for all of Achaja's tools.
#[cfg(windows)]
fn write_launcher(paths: &Paths) -> Result<()> {
    let file = paths.data.join("achaja.cmd");
    let script = format!("@echo off\r\n\"{}\" %*\r\n", paths.exe.display());
    if read_text(&file).as_deref() != Some(script.as_str()) {
        write_text(&file, &script)?;
    }
    Ok(())
}

/// The same name on macOS, as a shell script, so the rules stay the same.
#[cfg(not(windows))]
fn write_launcher(paths: &Paths) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    const EXECUTABLE: u32 = 0o755;
    let file = paths.data.join("achaja.cmd");
    let script = format!("#!/bin/sh\nexec \"{}\" \"$@\"\n", paths.exe.display());
    if read_text(&file).as_deref() != Some(script.as_str()) {
        write_text(&file, &script)?;
    }
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(EXECUTABLE))?;
    Ok(())
}

/// Replaces "__ACHAJA_EXE__" in every string of the template.
fn fill(value: &mut Value, exe: &str) {
    match value {
        Value::String(text) => *text = text.replace("__ACHAJA_EXE__", exe),
        Value::Array(items) => items.iter_mut().for_each(|item| fill(item, exe)),
        Value::Object(map) => map.values_mut().for_each(|item| fill(item, exe)),
        _ => {}
    }
}

/// The hooks settings for this install; the language chosen earlier is kept.
pub fn settings(paths: &Paths, config: &Config) -> Value {
    let mut template = read_value(&paths.bundled("claude/settings.json"));
    let exe = paths.exe.to_string_lossy().replace('\\', "/");
    fill(&mut template, &exe);
    let current = read_value(&paths.claude_dir().join("settings.json"));
    let language = current
        .get("language")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| {
            if config.language() == "en" {
                "english".into()
            } else {
                "polish".into()
            }
        });
    if let Value::Object(map) = &mut template {
        map.insert("language".into(), Value::String(language));
    }
    template
}

/// Everything of the workspace except the folder trust: Achaja's CLAUDE.md, skills and
/// settings.json (the user's CLAUDE.local.md, settings.local.json and own skills stay as they are),
/// and achaja.cmd.
pub fn write_files(paths: &Paths, config: &Config) -> Result<()> {
    let dir = paths.claude_dir();
    std::fs::create_dir_all(&dir)?;
    copy_tree(&paths.bundled("claude/CLAUDE.md"), &dir.join("CLAUDE.md"))?;
    copy_tree(&paths.bundled("claude/skills"), &dir.join("skills"))?;
    let wanted = settings(paths, config);
    if read_value(&dir.join("settings.json")) != wanted {
        write_json(&dir.join("settings.json"), &wanted)?;
    }
    write_launcher(paths)
}

pub fn prepare(paths: &Paths, config: &Config) -> Result<()> {
    write_files(paths, config)?;
    super::trust::trust(&paths.data)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_templates_and_keeps_local_files() {
        let (data, resources) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let bundled = resources.path().join("claude");
        std::fs::create_dir_all(bundled.join("skills").join("poczta")).unwrap();
        std::fs::write(bundled.join("CLAUDE.md"), "rules").unwrap();
        std::fs::write(bundled.join("skills").join("poczta").join("SKILL.md"), "mail").unwrap();
        std::fs::write(
            bundled.join("settings.json"),
            r#"{"hooks": {"x": "__ACHAJA_EXE__ hook gate"}}"#,
        )
        .unwrap();
        let paths = Paths::at(data.path(), resources.path());
        let dir = paths.claude_dir();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("CLAUDE.local.md"), "mine").unwrap();
        std::fs::write(dir.join("settings.local.json"), "{}").unwrap();
        write_files(&paths, &Config::new(Value::Null)).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("CLAUDE.md")).unwrap(), "rules");
        assert!(dir.join("skills").join("poczta").join("SKILL.md").is_file());
        assert!(read_value(&dir.join("settings.json"))["hooks"]["x"]
            .as_str()
            .unwrap()
            .ends_with(" hook gate"));
        assert_eq!(std::fs::read_to_string(dir.join("CLAUDE.local.md")).unwrap(), "mine");
        assert_eq!(std::fs::read_to_string(dir.join("settings.local.json")).unwrap(), "{}");
        assert!(data.path().join("achaja.cmd").is_file());
    }
}
