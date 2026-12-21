//! The light or dark look chosen straight from the window's top bar (app.theme), without going
//! through the whole settings form.

use serde_json::{json, Value};

use crate::error::{AppError, Result};
use crate::paths::Paths;

pub const THEMES: [&str; 3] = ["auto", "light", "dark"];

/// Writes app.theme into config.json; an unknown value is refused.
pub fn save(paths: &Paths, theme: &str) -> Result<()> {
    let mut config = crate::config::load_raw(paths)?;
    set(&mut config, theme)?;
    crate::config::save_raw(paths, &config)
}

fn set(config: &mut Value, theme: &str) -> Result<()> {
    if !THEMES.contains(&theme) {
        return Err(AppError::msg(format!("unknown theme: {theme}")));
    }
    if !config.is_object() {
        *config = json!({});
    }
    let app = config
        .as_object_mut()
        .map(|root| root.entry("app").or_insert_with(|| json!({})));
    match app.and_then(Value::as_object_mut) {
        Some(app) => {
            app.insert("theme".into(), json!(theme));
            Ok(())
        }
        None => Err(AppError::msg("config.json: \"app\" is not an object")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_the_theme_and_keeps_the_rest() {
        let mut config = json!({"app": {"style": "orzel"}, "language": "pl"});
        set(&mut config, "dark").unwrap();
        assert_eq!(config["app"]["theme"], "dark");
        assert_eq!(config["app"]["style"], "orzel");
        assert_eq!(config["language"], "pl");
    }

    #[test]
    fn refuses_an_unknown_theme() {
        let mut config = json!({});
        assert!(set(&mut config, "pink").is_err());
        assert!(config.get("app").is_none());
    }
}
