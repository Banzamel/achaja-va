//! The version in package.json and CHANGELOG.md: `stamp` moves the "Unreleased" notes into a
//! "## [x.y.z] - date" section (npm's version hook) and keeps the comparison links at the bottom
//! in sync; `check` verifies a tag against package.json and the changelog; `notes` writes the
//! version's section as the GitHub release text.

use regex::Regex;

use crate::{package_version, root};

const REPO: &str = "https://github.com/Banzamel/achaja-va";

/// The changelog with `version` released on `date` (None when it has no Unreleased notes).
pub fn stamped(log: &str, version: &str, date: &str) -> Result<String, String> {
    if log.contains(&format!("## [{version}]")) {
        return Ok(log.to_string());
    }
    let unreleased = Regex::new(r"(?s)## \[Unreleased\][ \t]*\n(.*?)(\n## \[|\z)").map_err(|e| e.to_string())?;
    let found = unreleased
        .captures(log)
        .ok_or("CHANGELOG.md has no \"## [Unreleased]\" section")?;
    let notes = found.get(1).map_or("", |group| group.as_str()).trim();
    if notes.is_empty() {
        return Err("CHANGELOG.md: add your changes under \"## [Unreleased]\" before bumping the version.".into());
    }
    let whole = found.get(0).map_or(0..0, |group| group.range());
    let tail = found.get(2).map_or("", |group| group.as_str());
    let mut next = format!(
        "{}## [Unreleased]\n\n## [{version}] - {date}\n\n{notes}\n{tail}{}",
        &log[..whole.start],
        &log[whole.end..]
    );
    let previous = Regex::new(r"(?m)^## \[(\d+\.\d+\.\d+[^\]]*)\]")
        .map_err(|e| e.to_string())?
        .captures(log)
        .and_then(|captures| captures.get(1))
        .map(|group| group.as_str().to_string());
    let link = previous.map_or(format!("{REPO}/releases/tag/v{version}"), |previous| {
        format!("{REPO}/compare/v{previous}...v{version}")
    });
    let links = Regex::new(r"(?m)^\[Unreleased\]: .*$").map_err(|e| e.to_string())?;
    next = links
        .replace(
            &next,
            format!("[Unreleased]: {REPO}/compare/v{version}...HEAD\n[{version}]: {link}").as_str(),
        )
        .into_owned();
    Ok(next)
}

pub fn stamp() -> Result<(), String> {
    let version = package_version()?;
    let path = root().join("CHANGELOG.md");
    let log = std::fs::read_to_string(&path).map_err(|e| format!("CHANGELOG.md: {e}"))?;
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let next = stamped(&log, &version, &date)?;
    if next == log {
        println!("CHANGELOG already has {version}");
        return Ok(());
    }
    std::fs::write(&path, next).map_err(|e| format!("CHANGELOG.md: {e}"))?;
    println!("CHANGELOG: released {version} ({date})");
    Ok(())
}

pub fn check(tag: Option<&str>) -> Result<(), String> {
    let version = package_version()?;
    if !Regex::new(r"^\d+\.\d+\.\d+(-[\w.]+)?$")
        .map_err(|e| e.to_string())?
        .is_match(&version)
    {
        return Err(format!("package.json version \"{version}\" is not SemVer"));
    }
    let tag = tag
        .map(str::to_string)
        .or_else(|| std::env::var("GITHUB_REF_NAME").ok())
        .filter(|tag| !tag.is_empty());
    if let Some(tag) = &tag {
        if *tag != format!("v{version}") {
            return Err(format!("tag {tag} does not match package.json version v{version}"));
        }
    }
    let log = std::fs::read_to_string(root().join("CHANGELOG.md")).map_err(|e| format!("CHANGELOG.md: {e}"))?;
    if !log.contains(&format!("## [{version}]")) {
        return Err(format!("CHANGELOG.md has no \"## [{version}]\" section"));
    }
    println!(
        "✔ version {version}{}",
        tag.map(|tag| format!(" matches tag {tag}")).unwrap_or_default()
    );
    Ok(())
}

/// The section of `version` (without its heading).
pub fn section(log: &str, version: &str) -> Option<String> {
    let heading = Regex::new(&format!(
        r"## \[{}\][^\n]*\n([\s\S]*?)(\n## \[|\n\[[^\]]+\]: |$)",
        regex::escape(version)
    ))
    .ok()?;
    heading
        .captures(log)
        .and_then(|captures| captures.get(1))
        .map(|group| group.as_str().trim().to_string())
}

pub fn notes(out: &str) -> Result<(), String> {
    let version = package_version()?;
    let log = std::fs::read_to_string(root().join("CHANGELOG.md")).map_err(|e| format!("CHANGELOG.md: {e}"))?;
    let body = section(&log, &version).ok_or(format!("CHANGELOG.md has no \"## [{version}]\" section"))?;
    let text = format!("{body}\n\n**Download:** `AchajaSetup-{version}.exe` below. Installed copies update themselves (also the Python versions up to 0.13.2).\n");
    let path = root().join(out);
    std::fs::write(&path, text).map_err(|e| format!("{out}: {e}"))?;
    println!("release notes for {version} -> {out}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "# Changelog\n\n## [Unreleased]\n\n- New thing.\n\n## [0.16.1] - 2026-11-20\n\n- Old thing.\n\n[Unreleased]: https://github.com/Banzamel/achaja-va/compare/v0.16.1...HEAD\n[0.16.1]: x\n";

    #[test]
    fn stamps_the_unreleased_notes_and_links() {
        let next = stamped(LOG, "0.17.0", "2026-11-28").unwrap();
        assert!(next.contains("## [Unreleased]\n\n## [0.17.0] - 2026-11-28\n\n- New thing.\n\n## [0.16.1]"));
        assert!(next.contains("[Unreleased]: https://github.com/Banzamel/achaja-va/compare/v0.17.0...HEAD\n[0.17.0]: https://github.com/Banzamel/achaja-va/compare/v0.16.1...v0.17.0"));
        assert_eq!(section(&next, "0.17.0").as_deref(), Some("- New thing."));
        assert_eq!(
            stamped(&next, "0.17.0", "x").unwrap(),
            next,
            "a second stamp changes nothing"
        );
        assert!(stamped("## [Unreleased]\n\n## [0.1.0]\n", "0.2.0", "d").is_err());
    }
}
