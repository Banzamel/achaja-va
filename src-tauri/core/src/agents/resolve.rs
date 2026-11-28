//! Project folders (every subfolder of agents.project_roots) and matching a dictated project
//! name: aliases, exact and normalized names, a unique substring, then the closest match.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;

use crate::config::Config;
use crate::error::{AppError, Result};
use crate::text::close_match;

/// How similar a dictated name must be to a project's to count as it.
const CLOSE_ENOUGH: f64 = 0.6;

pub fn norm(name: &str) -> String {
    let lower = name.to_lowercase();
    let stripped = ["project-", "project_", "project ", "work-", "work_", "work "]
        .iter()
        .find_map(|prefix| lower.strip_prefix(prefix))
        .unwrap_or(&lower)
        .to_string();
    stripped.replace(['-', '_', ' '], "")
}

pub fn all_projects(config: &Config) -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    for root in config.strs("agents.project_roots") {
        for entry in std::fs::read_dir(&root).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.path().is_dir() && !name.starts_with('.') {
                out.insert(name, entry.path());
            }
        }
    }
    out
}

pub fn aliases(config: &Config) -> BTreeMap<String, String> {
    match config.get("agents.aliases") {
        Some(Value::Object(map)) => map
            .iter()
            .filter_map(|(alias, project)| {
                project
                    .as_str()
                    .map(|project| (alias.to_lowercase(), project.to_string()))
            })
            .collect(),
        _ => BTreeMap::new(),
    }
}

pub fn resolve(query: &str, config: &Config) -> Result<(String, PathBuf)> {
    let projects = all_projects(config);
    let alias = aliases(config);
    let wanted = query.trim().to_lowercase();
    let found = |name: &str| projects.get(name).map(|path| (name.to_string(), path.clone()));
    if let Some(hit) = alias.get(&wanted).and_then(|name| found(name)) {
        return Ok(hit);
    }
    if let Some(hit) = found(query) {
        return Ok(hit);
    }
    let by_norm: BTreeMap<String, String> = projects.keys().map(|name| (norm(name), name.clone())).collect();
    let wanted = norm(&wanted);
    if let Some(hit) = by_norm.get(&wanted).and_then(|name| found(name)) {
        return Ok(hit);
    }
    let overlaps = |key: &str| !wanted.is_empty() && (key.contains(&wanted) || wanted.contains(key));
    let partial: Vec<&String> = by_norm
        .iter()
        .filter(|(key, _)| overlaps(key))
        .map(|(_, name)| name)
        .collect();
    if let [only] = partial[..] {
        if let Some(hit) = found(only) {
            return Ok(hit);
        }
    }
    let candidates: Vec<&str> = by_norm
        .keys()
        .map(String::as_str)
        .chain(alias.keys().map(String::as_str))
        .collect();
    if let Some(close) = close_match(&wanted, candidates, CLOSE_ENOUGH) {
        let name = by_norm.get(close).or_else(|| alias.get(close));
        if let Some(hit) = name.and_then(|name| found(name)) {
            return Ok(hit);
        }
    }
    Err(AppError::msg(format!(
        "Nie rozpoznano projektu '{query}'. Dostepne: {}",
        projects.keys().cloned().collect::<Vec<_>>().join(", ")
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_dictated_names() {
        let root = tempfile::tempdir().unwrap();
        for project in ["project-vision", "taxi-app", "shop"] {
            std::fs::create_dir(root.path().join(project)).unwrap();
        }
        let config =
            Config::new(serde_json::json!({"agents": {"project_roots": [root.path()], "aliases": {"sklep": "shop"}}}));
        assert_eq!(resolve("vision", &config).unwrap().0, "project-vision");
        assert_eq!(resolve("Sklep", &config).unwrap().0, "shop");
        assert_eq!(resolve("taxi", &config).unwrap().0, "taxi-app");
        assert_eq!(resolve("taksi app", &config).unwrap().0, "taxi-app");
        assert!(resolve("zzz", &config).is_err());
    }
}
