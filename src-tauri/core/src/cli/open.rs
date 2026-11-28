//! `achaja open <program | address | file>`: what the voice session used PowerShell's
//! Start-Process for, on every system - ShellExecute on Windows ("calc", "notepad",
//! "https://…", a document opens in its program), `open` on macOS, `xdg-open` on Linux.

use crate::error::{AppError, Result};

/// Something we can hand to the system: no line breaks or control characters.
pub fn valid(target: &str) -> bool {
    let t = target.trim();
    !t.is_empty() && t.len() <= 2048 && !t.chars().any(char::is_control)
}

#[cfg(windows)]
fn launch(target: &str) -> Result<()> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (verb, file) = (wide("open"), wide(target));
    // SAFETY: both strings are NUL-terminated and outlive the call; no window handle is needed.
    let code = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    // ShellExecute reports success with a value above 32
    if code > 32 {
        Ok(())
    } else {
        Err(AppError::msg(format!("Nie udalo sie otworzyc: {target} (kod {code}).")))
    }
}

#[cfg(not(windows))]
fn launch(target: &str) -> Result<()> {
    let program = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    // a bare program name on macOS opens the application of that name
    let mut cmd = std::process::Command::new(program);
    if cfg!(target_os = "macos") && !target.contains('/') && !target.contains(':') {
        cmd.arg("-a");
    }
    let status = cmd
        .arg(target)
        .status()
        .map_err(|e| AppError::msg(format!("{program}: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(AppError::msg(format!("Nie udalo sie otworzyc: {target}.")))
    }
}

pub fn run(target: &[String]) -> Result<i32> {
    let target = target.join(" ");
    if !valid(&target) {
        return Err(AppError::msg(
            "Podaj program, adres albo plik, np. achaja open calc albo achaja open https://…",
        ));
    }
    launch(target.trim())?;
    println!("Otwarto: {}", target.trim());
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_empty_and_control_characters() {
        assert!(valid("calc") && valid("https://example.com/a b"));
        assert!(!valid("  ") && !valid("calc\nshutdown"));
    }
}
