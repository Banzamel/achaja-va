//! What macOS 14+ keeps about the current wallpaper (com.apple.wallpaper/Store/Index.plist): a
//! binary plist whose choice sits inside as more plists packed into data. Every text in it is
//! looked at: the picture files it names, the ids of aerial (moving) wallpapers and the names of
//! the system's own wallpapers (com.apple.wallpaper.choice.<name>), which name no file.

use regex::bytes::Regex;

/// Plists packed inside plists; deeper ones are not looked into.
const MAX_DEPTH: u32 = 8;
const NESTED: &[u8] = b"bplist";
const PICTURES: [&str; 8] = ["heic", "jpg", "jpeg", "png", "tif", "tiff", "gif", "mov"];

#[derive(Debug, Default, PartialEq)]
pub struct Choice {
    /// Paths of the pictures named (file:// links decoded, or plain paths), in the order found.
    pub files: Vec<String>,
    /// Ids of aerial wallpapers (their videos are named after them).
    pub aerials: Vec<String>,
    /// The kinds of wallpaper chosen ("com.apple.wallpaper.choice.sequoia").
    pub providers: Vec<String>,
}

pub fn read(plist: &[u8]) -> Choice {
    let mut texts = Vec::new();
    collect_bytes(plist, &mut texts, 0);
    let mut choice = Choice::default();
    for text in &texts {
        scan(text, &mut choice);
    }
    choice
}

/// Strings of a plist (and of the plists packed in its data); bytes that are no plist as they are.
fn collect_bytes(bytes: &[u8], texts: &mut Vec<Vec<u8>>, depth: u32) {
    let parsed = bytes
        .starts_with(NESTED)
        .then(|| plist::Value::from_reader(std::io::Cursor::new(bytes)).ok())
        .flatten();
    match parsed {
        Some(value) if depth < MAX_DEPTH => collect(&value, texts, depth + 1),
        _ => texts.push(bytes.to_vec()),
    }
}

fn collect(value: &plist::Value, texts: &mut Vec<Vec<u8>>, depth: u32) {
    match value {
        plist::Value::String(text) => texts.push(text.as_bytes().to_vec()),
        plist::Value::Data(bytes) => collect_bytes(bytes, texts, depth),
        plist::Value::Array(items) => items.iter().for_each(|item| collect(item, texts, depth)),
        plist::Value::Dictionary(entries) => entries.values().for_each(|item| collect(item, texts, depth)),
        _ => {}
    }
}

fn add(list: &mut Vec<String>, item: String) {
    if !list.contains(&item) {
        list.push(item);
    }
}

fn scan(text: &[u8], choice: &mut Choice) {
    if let Ok(links) = Regex::new(r"(?-u)file://([^\x00-\x1f\x7f-\xff<>]+)") {
        for found in links.captures_iter(text) {
            add(&mut choice.files, decode(&String::from_utf8_lossy(&found[1])));
        }
    }
    if let Some(path) = plain_path(text) {
        add(&mut choice.files, path);
    }
    // ids are upper case in older stores, lower case in some newer ones
    if let Ok(ids) = Regex::new(r"(?i)[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}") {
        for found in ids.find_iter(text) {
            add(
                &mut choice.aerials,
                String::from_utf8_lossy(found.as_bytes()).to_uppercase(),
            );
        }
    }
    if let Ok(providers) = Regex::new(r"com\.apple\.wallpaper\.choice\.[A-Za-z0-9_.-]+") {
        for found in providers.find_iter(text) {
            add(
                &mut choice.providers,
                String::from_utf8_lossy(found.as_bytes()).into_owned(),
            );
        }
    }
}

/// A whole string that is a path to a picture ("/System/Library/Desktop Pictures/Sequoia.heic").
fn plain_path(text: &[u8]) -> Option<String> {
    let path = std::str::from_utf8(text).ok()?.trim();
    let extension = std::path::Path::new(path).extension()?.to_string_lossy().to_lowercase();
    (path.starts_with('/') && PICTURES.contains(&extension.as_str())).then(|| path.to_string())
}

/// "%20" and the other escapes of a file link back into characters.
fn decode(link: &str) -> String {
    let bytes = link.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = bytes[i] == b'%' && i + 2 < bytes.len();
        let value = escaped
            .then(|| std::str::from_utf8(&bytes[i + 1..i + 3]).ok())
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match value {
            Some(byte) => {
                out.push(byte);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binary(value: &plist::Value) -> Vec<u8> {
        let mut out = Vec::new();
        value.to_writer_binary(&mut out).unwrap();
        out
    }

    #[test]
    fn finds_pictures_and_aerials_in_raw_bytes() {
        let mut plist = b"bplist00\x01\x02Choice\x00".to_vec();
        plist.extend_from_slice(b"file:///Users/a/Pictures/Morze%20B%C5%82%C4%99kitne.heic\x00\x10");
        plist.extend_from_slice(b"assetID\x5f\x10\x24b2fc91ed-6891-4deb-85a1-268b2b4160b6\x00");
        plist.extend_from_slice(b"Provider\x5fcom.apple.wallpaper.choice.sequoia\x00");
        let choice = read(&plist);
        assert_eq!(choice.files, ["/Users/a/Pictures/Morze Błękitne.heic"]);
        assert_eq!(choice.aerials, ["B2FC91ED-6891-4DEB-85A1-268B2B4160B6"]);
        assert_eq!(choice.providers, ["com.apple.wallpaper.choice.sequoia"]);
        assert_eq!(read(b"nothing"), Choice::default());
    }

    #[test]
    fn looks_into_plists_packed_in_data() {
        // non-ASCII strings are UTF-16 in a binary plist: a plain byte scan would miss them
        let mut inner = plist::Dictionary::new();
        inner.insert(
            "relative".into(),
            "file:///Users/a/Obrazy/Morze%20%C5%81%C3%B3d%C5%BA.jpg".into(),
        );
        inner.insert("path".into(), "/Users/a/Obrazy/Żaglówka.heic".into());
        inner.insert("assetID".into(), "B2FC91ED-6891-4DEB-85A1-268B2B4160B6".into());
        let mut outer = plist::Dictionary::new();
        outer.insert("Configuration".into(), plist::Value::Data(binary(&inner.into())));
        let choice = read(&binary(&outer.into()));
        assert!(choice.files.contains(&"/Users/a/Obrazy/Morze Łódź.jpg".to_string()));
        assert!(choice.files.contains(&"/Users/a/Obrazy/Żaglówka.heic".to_string()));
        assert_eq!(choice.aerials, ["B2FC91ED-6891-4DEB-85A1-268B2B4160B6"]);
    }
}
