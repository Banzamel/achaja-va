//! Key names the listener and the Terminal tab send to the Claude console: space, enter, esc,
//! backspace, ctrl+u, up, down, tab, or "text:<any text>" typed character by character. Windows
//! gets console key events, macOS the bytes a terminal sends.

pub const LEFT_CTRL_PRESSED: u32 = 0x0008;
pub const ENHANCED_KEY: u32 = 0x0100;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub vk: u16,
    pub scan: u16,
    pub ch: u16,
    pub ctrl: u32,
}

fn named(name: &str) -> Option<Key> {
    let key = |vk, scan, ch: char, ctrl| {
        Some(Key {
            vk,
            scan,
            ch: ch as u16,
            ctrl,
        })
    };
    match name {
        "space" => key(0x20, 0x39, ' ', 0),
        "enter" => key(0x0D, 0x1C, '\r', 0),
        "esc" => key(0x1B, 0x01, '\u{1b}', 0),
        "backspace" => key(0x08, 0x0E, '\u{8}', 0),
        "ctrl+u" => key(0x55, 0x16, '\u{15}', LEFT_CTRL_PRESSED),
        "up" => key(0x26, 0x48, '\0', ENHANCED_KEY),
        "down" => key(0x28, 0x50, '\0', ENHANCED_KEY),
        "tab" => key(0x09, 0x0F, '\t', 0),
        _ => None,
    }
}

/// The key presses (each one down and up) for a list of key names; unknown names are skipped.
pub fn expand(keys: &[String]) -> Vec<Key> {
    let mut out = Vec::new();
    for key in keys {
        if let Some(text) = key.strip_prefix("text:") {
            for unit in text.encode_utf16() {
                out.push(Key {
                    vk: 0,
                    scan: 0,
                    ch: unit,
                    ctrl: 0,
                });
            }
        } else if let Some(named_key) = named(key) {
            out.push(named_key);
        }
    }
    out
}

/// The bytes a terminal sends for the key names (the session's pseudo-terminal on macOS).
pub fn terminal_bytes(keys: &[String]) -> Vec<u8> {
    let mut out = Vec::new();
    for key in keys {
        if let Some(text) = key.strip_prefix("text:") {
            out.extend_from_slice(text.as_bytes());
            continue;
        }
        let bytes: &[u8] = match key.as_str() {
            "space" => b" ",
            "enter" => b"\r",
            "esc" => b"\x1b",
            "backspace" => b"\x7f",
            "ctrl+u" => b"\x15",
            "up" => b"\x1b[A",
            "down" => b"\x1b[B",
            "tab" => b"\t",
            _ => b"",
        };
        out.extend_from_slice(bytes);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_bytes_of_names_and_text() {
        let bytes = terminal_bytes(&["ctrl+u".into(), "text:żó".into(), "up".into(), "nope".into()]);
        assert_eq!(bytes, [b"\x15".as_slice(), "żó".as_bytes(), b"\x1b[A"].concat());
        // Enter is a carriage return: a line feed only starts a new line in Claude Code's input
        assert_eq!(terminal_bytes(&["enter".into()]), b"\r");
    }

    #[test]
    fn expands_names_and_text() {
        let keys = expand(&["ctrl+u".into(), "text:ok".into(), "nope".into()]);
        assert_eq!(keys.len(), 3);
        assert_eq!(keys[0].ctrl, LEFT_CTRL_PRESSED);
        assert_eq!(keys[1].ch, 'o' as u16);
    }
}
