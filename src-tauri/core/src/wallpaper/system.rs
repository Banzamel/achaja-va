//! The system's own wallpapers (Sequoia, Sonoma, Tahoe...) name no file in the store, only their
//! kind ("com.apple.wallpaper.choice.sequoia"): the picture of that name is looked up among the
//! files of /System/Library/Desktop Pictures.

const PREFIX: &str = "com.apple.wallpaper.choice.";
/// Parts of a kind that name no picture.
const GENERIC: [&str; 12] = [
    "aerials",
    "image",
    "images",
    "dynamic",
    "solid",
    "color",
    "colors",
    "photos",
    "shuffle",
    "default",
    "macos",
    "wallpaper",
];
const SHORTEST_NAME: usize = 3;
const PREFERRED: &str = "heic";

/// The file name (of `names`) that a chosen kind points to, a HEIC first.
pub fn picture_named(providers: &[String], names: &[String]) -> Option<String> {
    let words: Vec<String> = providers
        .iter()
        .filter_map(|provider| provider.strip_prefix(PREFIX))
        .flat_map(|rest| rest.split(['.', '-', '_']))
        .map(plain)
        .filter(|word| word.len() >= SHORTEST_NAME && !GENERIC.contains(&word.as_str()))
        .collect();
    words.iter().find_map(|word| best_of(word, names))
}

fn best_of(word: &str, names: &[String]) -> Option<String> {
    let mut found: Vec<&String> = names.iter().filter(|name| plain(stem(name)).contains(word)).collect();
    // a HEIC first (the dynamic one of the set), then the shortest name ("Sequoia" before "Sequoia Sunrise")
    found.sort_by_key(|name| (!name.to_lowercase().ends_with(PREFERRED), name.len()));
    found.first().map(|name| (*name).clone())
}

fn stem(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// Lower case letters and digits only: "Tahoe Day" -> "tahoeday".
fn plain(text: &str) -> String {
    text.chars()
        .filter(|letter| letter.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn finds_the_picture_of_a_system_wallpaper() {
        let names = list(&[
            "Sequoia Sunrise.jpg",
            "Sequoia.heic",
            "Sonoma.heic",
            "Tahoe Day.heic",
            ".thumbnails",
        ]);
        let sequoia = list(&["com.apple.wallpaper.choice.sequoia"]);
        assert_eq!(picture_named(&sequoia, &names).as_deref(), Some("Sequoia.heic"));
        let tahoe = list(&["com.apple.wallpaper.choice.dynamic", "com.apple.wallpaper.choice.tahoe"]);
        assert_eq!(picture_named(&tahoe, &names).as_deref(), Some("Tahoe Day.heic"));
        let aerial = list(&["com.apple.wallpaper.choice.aerials"]);
        assert_eq!(picture_named(&aerial, &names), None);
    }
}
