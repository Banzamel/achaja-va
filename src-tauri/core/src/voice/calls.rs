//! Is another program using the microphone right now (a Teams, Zoom or Meet call)? Windows keeps
//! it under HKCU\...\CapabilityAccessManager\ConsentStore\microphone: an app whose
//! LastUsedTimeStop is 0 after a LastUsedTimeStart is recording now. Achaja itself (its wake-word
//! listener) and Claude Code (dictation) do not count. Only read; nothing is changed.

/// The exe or package names that never count as "a call".
pub const OWN: &[&str] = &["achaja.exe", "claude.exe", "node.exe"];

/// "P:#Achaja#Achaja.exe" -> "achaja.exe"; a package family name stays as it is.
pub fn app_name(key: &str) -> String {
    key.rsplit('#').next().unwrap_or(key).to_lowercase()
}

/// From (key, start, stop) entries: the first app recording now that is not ours.
pub fn recording(entries: &[(String, u64, u64)]) -> Option<String> {
    entries
        .iter()
        .filter(|(_, start, stop)| *start > 0 && *stop == 0)
        .map(|(key, _, _)| app_name(key))
        .find(|name| !OWN.contains(&name.as_str()))
}

#[cfg(windows)]
pub fn in_use() -> Option<String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    const ROOT: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone";
    let root = RegKey::predef(HKEY_CURRENT_USER).open_subkey(ROOT).ok()?;
    let mut entries = Vec::new();
    let mut read = |key: &RegKey, name: &str| {
        if let Ok(app) = key.open_subkey(name) {
            let start: u64 = app.get_value("LastUsedTimeStart").unwrap_or(0);
            let stop: u64 = app.get_value("LastUsedTimeStop").unwrap_or(0);
            entries.push((name.to_string(), start, stop));
        }
    };
    // Store apps (the new Teams) sit directly under the key, desktop programs under NonPackaged
    for name in root
        .enum_keys()
        .filter_map(Result::ok)
        .filter(|name| name != "NonPackaged")
    {
        read(&root, &name);
    }
    if let Ok(desktop) = root.open_subkey("NonPackaged") {
        for name in desktop.enum_keys().filter_map(Result::ok) {
            read(&desktop, &name);
        }
    }
    recording(&entries)
}

// macOS (part of the macOS port, tested on a Mac): CoreAudio's process objects
// (kAudioHardwarePropertyProcessObjectList, macOS 14.2+) with kAudioProcessPropertyIsRunningInput
// and kAudioProcessPropertyPID give the processes recording now; our own PID and claude are
// skipped exactly like OWN here. Older macOS only knows "the mic is busy", which Achaja's own
// listener always makes true, so there the switch stays manual.
#[cfg(not(windows))]
pub fn in_use() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_other_apps_recording_now() {
        let entry = |key: &str, start: u64, stop: u64| (key.to_string(), start, stop);
        assert_eq!(
            recording(&[entry("P:#Achaja#Achaja.exe", 5, 0), entry("C:#x#ms-teams.exe", 9, 10)]),
            None
        );
        assert_eq!(
            recording(&[entry("C:#Program Files#Zoom#bin#Zoom.exe", 7, 0)]),
            Some("zoom.exe".to_string())
        );
        assert_eq!(
            recording(&[entry("MSTeams_8wekyb3d8bbwe", 3, 0)]),
            Some("msteams_8wekyb3d8bbwe".to_string())
        );
    }
}
