//! A session that keeps ending right after its start (a conversation that cannot be continued, an
//! extra the organization refuses): the next starts get more careful, and the chat says why.

/// A session that lived shorter than this (seconds) ended "at once".
pub const QUICK_END: f64 = 90.0;
/// Start levels: as configured, then a new conversation, then also without the extras.
pub const NEW_CONVERSATION: u8 = 1;
pub const PLAIN: u8 = 2;
/// The reason shown in the chat: at most this many characters of the last screen.
const REASON_CHARS: usize = 240;
/// Lines of the last screen that say nothing (Claude Code's frame and hints).
const NOISE: [&str; 3] = ["─", "? for shortcuts", "esc to"];

/// Claude Code's own words when its npm package lost its program (an update without scripts).
const BROKEN_INSTALL: [&str; 2] = ["install.cjs", "postinstall"];

/// True when the session ended because Claude Code itself is broken, not Achaja's start.
pub fn broken_install(ending: &str) -> bool {
    BROKEN_INSTALL.iter().any(|mark| ending.contains(mark))
}

/// The start level after `quick_ends` sessions in a row ended at once.
pub fn level(quick_ends: u32) -> u8 {
    quick_ends.min(u32::from(PLAIN)) as u8
}

/// The last meaningful lines of the session's last screen, short enough for one chat line.
pub fn reason(ending: &str) -> String {
    let screen = ending.split_once("last screen:").map_or(ending, |(_, screen)| screen);
    let lines: Vec<&str> = screen
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !NOISE.iter().any(|noise| line.contains(noise)))
        .collect();
    let tail = lines[lines.len().saturating_sub(3)..].join(" · ");
    let mut short: String = tail.chars().take(REASON_CHARS).collect();
    if tail.chars().count() > REASON_CHARS {
        short.push('…');
    }
    short
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_broken_claude_code() {
        assert!(broken_install(
            "Run the postinstall manually: node node_modules/x/install.cjs"
        ));
        assert!(!broken_install("Error: Remote Control is disabled"));
    }

    #[test]
    fn gets_more_careful_and_stops_there() {
        assert_eq!(level(0), 0);
        assert_eq!(level(1), NEW_CONVERSATION);
        assert_eq!(level(7), PLAIN);
    }

    #[test]
    fn keeps_the_last_lines_that_say_something() {
        let ending = "exit 1; last screen:\n╭────╮\nWelcome\nError: Remote Control is disabled\n? for shortcuts\n";
        assert_eq!(reason(ending), "Welcome · Error: Remote Control is disabled");
        assert_eq!(reason(""), "");
    }
}
