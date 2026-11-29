//! Is another program using the microphone right now (a Teams, Zoom or Meet call)? Windows keeps
//! it under HKCU\...\CapabilityAccessManager\ConsentStore\microphone: an app whose
//! LastUsedTimeStop is 0 after a LastUsedTimeStart is recording now. Achaja itself (its wake-word
//! listener) and Claude Code (dictation) do not count. macOS asks CoreAudio. Only read; nothing
//! is changed.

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

/// macOS 14.2+: CoreAudio lists its client processes and which of them record now. Older
/// macOS only knows "the mic is busy", which Achaja's own listener always makes true, so there
/// the switch stays manual.
#[cfg(target_os = "macos")]
pub fn in_use() -> Option<String> {
    let me = std::process::id();
    mac::recording_pids()
        .into_iter()
        .filter(|pid| *pid != me)
        .filter_map(crate::process::process_name)
        .find(|name| !OWN.contains(&name.as_str()))
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::c_void;

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }

    #[link(name = "CoreAudio", kind = "framework")]
    extern "C" {
        fn AudioObjectGetPropertyDataSize(
            object: u32,
            address: *const Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
        ) -> i32;
        fn AudioObjectGetPropertyData(
            object: u32,
            address: *const Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
            data: *mut c_void,
        ) -> i32;
    }

    const fn code(name: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*name)
    }

    const SYSTEM_OBJECT: u32 = 1;
    const SCOPE_GLOBAL: u32 = code(b"glob");
    const ELEMENT_MAIN: u32 = 0;
    const PROCESS_LIST: u32 = code(b"prs#");
    const PROCESS_PID: u32 = code(b"ppid");
    const RUNNING_INPUT: u32 = code(b"piri");

    fn address(selector: u32) -> Address {
        Address {
            selector,
            scope: SCOPE_GLOBAL,
            element: ELEMENT_MAIN,
        }
    }

    /// One fixed-size value of an audio object.
    fn value<T: Default>(object: u32, selector: u32) -> Option<T> {
        let mut out = T::default();
        let mut size = std::mem::size_of::<T>() as u32;
        let target = (&mut out as *mut T).cast::<c_void>();
        // SAFETY: `size` is the size of `out`, which outlives the call.
        let status =
            unsafe { AudioObjectGetPropertyData(object, &address(selector), 0, std::ptr::null(), &mut size, target) };
        (status == 0).then_some(out)
    }

    fn processes() -> Vec<u32> {
        let list = address(PROCESS_LIST);
        let mut size = 0u32;
        // SAFETY: plain out-parameter; an older macOS without the property returns an error.
        if unsafe { AudioObjectGetPropertyDataSize(SYSTEM_OBJECT, &list, 0, std::ptr::null(), &mut size) } != 0 {
            return Vec::new();
        }
        // an empty Vec's pointer is dangling, which CoreAudio must never be handed
        let count = size as usize / std::mem::size_of::<u32>();
        if count == 0 {
            return Vec::new();
        }
        let mut objects = vec![0u32; count];
        let target = objects.as_mut_ptr().cast::<c_void>();
        // SAFETY: the buffer holds `size` bytes.
        let status =
            unsafe { AudioObjectGetPropertyData(SYSTEM_OBJECT, &list, 0, std::ptr::null(), &mut size, target) };
        if status != 0 {
            return Vec::new();
        }
        objects.truncate(size as usize / std::mem::size_of::<u32>());
        objects
    }

    /// The PIDs of the processes taking audio from a microphone now.
    pub fn recording_pids() -> Vec<u32> {
        processes()
            .into_iter()
            .filter(|object| value::<u32>(*object, RUNNING_INPUT).unwrap_or(0) != 0)
            .filter_map(|object| value::<i32>(object, PROCESS_PID))
            .filter_map(|pid| u32::try_from(pid).ok())
            .collect()
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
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
