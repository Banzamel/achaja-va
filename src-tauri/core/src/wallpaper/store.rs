//! What macOS 14+ keeps about the current wallpaper (com.apple.wallpaper/Store/Index.plist, a
//! binary plist with the choice nested inside as raw bytes): the picture files it names and the
//! ids of aerial (moving) wallpapers. Read by scanning for text, which needs no plist parser.

use regex::bytes::Regex;

#[derive(Debug, Default, PartialEq)]
pub struct Choice {
    /// Paths of the pictures named (file:// links, decoded), in the order found.
    pub files: Vec<String>,
    /// Ids of aerial wallpapers (their videos are named after them).
    pub aerials: Vec<String>,
}

pub fn read(plist: &[u8]) -> Choice {
    let mut choice = Choice::default();
    if let Ok(links) = Regex::new(r"(?-u)file://([^\x00-\x1f\x7f-\xff<>]+)") {
        for found in links.captures_iter(plist) {
            let path = decode(&String::from_utf8_lossy(&found[1]));
            if !choice.files.contains(&path) {
                choice.files.push(path);
            }
        }
    }
    if let Ok(ids) = Regex::new(r"[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}") {
        for found in ids.find_iter(plist) {
            let id = String::from_utf8_lossy(found.as_bytes()).into_owned();
            if !choice.aerials.contains(&id) {
                choice.aerials.push(id);
            }
        }
    }
    choice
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

    #[test]
    fn finds_pictures_and_aerials() {
        let mut plist = b"bplist00\x01\x02Choice\x00".to_vec();
        plist.extend_from_slice(b"file:///Users/a/Pictures/Morze%20B%C5%82%C4%99kitne.heic\x00\x10");
        plist.extend_from_slice(b"assetID\x5f\x10\x24B2FC91ED-6891-4DEB-85A1-268B2B4160B6\x00");
        let choice = read(&plist);
        assert_eq!(choice.files, ["/Users/a/Pictures/Morze Błękitne.heic"]);
        assert_eq!(choice.aerials, ["B2FC91ED-6891-4DEB-85A1-268B2B4160B6"]);
        assert_eq!(read(b"nothing"), Choice::default());
    }
}
