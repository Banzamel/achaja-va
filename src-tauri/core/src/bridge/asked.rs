//! The posts the user had Achaja send (from the voice session, not a background answer), with the
//! thread they were asked in: the answer is then shown to the user, in the same place. Kept in
//! state\bridge_asked.json as post id -> thread.

use serde_json::{json, Map, Value};

use crate::paths::Paths;
use crate::state;

const FILE: &str = "bridge_asked.json";
const KEPT: usize = 200;

fn all(paths: &Paths) -> Map<String, Value> {
    state::read(paths, FILE).as_object().cloned().unwrap_or_default()
}

pub fn remember(paths: &Paths, post_id: &str, thread: &str) {
    let mut asked = all(paths);
    asked.insert(post_id.to_string(), json!(thread));
    // ids start with the time, so the smallest one is the oldest
    while asked.len() > KEPT {
        let Some(oldest) = asked.keys().min().cloned() else {
            break;
        };
        asked.remove(&oldest);
    }
    state::write(paths, FILE, &Value::Object(asked));
}

/// The thread the post was sent from ("" = the main conversation); None when the user did not ask.
pub fn thread(paths: &Paths, post_id: &str) -> Option<String> {
    all(paths).get(post_id)?.as_str().map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_where_the_user_asked() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        for i in 0..=KEPT {
            remember(&paths, &format!("{}-dom-x", 1000 + i), "abc");
        }
        assert_eq!(thread(&paths, "1001-dom-x").as_deref(), Some("abc"));
        assert!(thread(&paths, "1000-dom-x").is_none(), "the oldest is dropped");
        assert!(thread(&paths, "").is_none());
    }
}
