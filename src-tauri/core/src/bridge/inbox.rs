//! Which posts this instance still has to read: addressed to it or to everyone, not its own,
//! not read yet and from an instance it accepts (bridge.allow; empty = anyone in the folder).

use serde_json::{Map, Value};

use super::folder::{Post, EVERYONE};

pub fn unread(posts: &[Post], me: &str, receipts: &Map<String, Value>, allow: &[String]) -> Vec<Post> {
    posts
        .iter()
        .filter(|post| post.to == me || post.to == EVERYONE)
        .filter(|post| post.from != me)
        .filter(|post| !receipts.contains_key(&post.id))
        .filter(|post| allow.is_empty() || allow.contains(&post.from))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn post(id: &str, from: &str, to: &str) -> Post {
        Post {
            id: id.into(),
            from: from.into(),
            to: to.into(),
            topic: String::new(),
            reply_to: String::new(),
            text: "x".into(),
            at: 1.0,
        }
    }

    #[test]
    fn only_new_posts_for_me_from_accepted_senders() {
        let posts = [
            post("1", "praca", "dom"),
            post("2", "praca", "*"),
            post("3", "dom", "*"),
            post("4", "praca", "inny"),
            post("5", "obcy", "dom"),
        ];
        let receipts = json!({"2": 5.0}).as_object().cloned().unwrap();
        let ids = |list: Vec<Post>| list.into_iter().map(|post| post.id).collect::<Vec<_>>();
        assert_eq!(ids(unread(&posts, "dom", &receipts, &[])), ["1", "5"]);
        assert_eq!(ids(unread(&posts, "dom", &receipts, &["praca".into()])), ["1"]);
    }
}
