//! Starting the Achaja session: claude in a new console that starts hidden (no flash of a
//! terminal window; a pseudo-terminal on macOS), in the data folder, with the markers its hooks
//! recognize the session by and the Home Assistant token for .mcp.json.

use std::path::Path;

use crate::config::Config;
use crate::error::{AppError, Result};
use crate::json::read_text;
use crate::paths::Paths;
use crate::process::{clean_env, find_claude};

#[cfg(windows)]
use super::args::command_line;
use super::args::session_args;

/// The session's environment: ours without the markers of a parent Claude session.
pub fn session_env(paths: &Paths, hidden: bool) -> Vec<(String, String)> {
    let mut env = clean_env();
    env.push(("ACHAJA_SESSION".into(), "1".into()));
    env.push(("ACHAJA_EXE".into(), paths.exe.to_string_lossy().into_owned()));
    env.push(("ACHAJA_DATA".into(), paths.data.to_string_lossy().into_owned()));
    if hidden {
        env.push(("ACHAJA_APP".into(), "1".into()));
    }
    if let Some(token) = read_text(&paths.ha_token())
        .map(|token| token.trim().to_string())
        .filter(|token| !token.is_empty())
    {
        env.push(("HA_TOKEN".into(), token)); // only this session gets it, for ${HA_TOKEN} in .mcp.json
    }
    env.extend(crate::connectors::secrets::env(paths)); // ${ACHAJA_MCP_*} of the user's own servers
    env
}

/// Starts the session and returns claude's PID.
pub fn launch(paths: &Paths, config: &Config, resume: bool, hidden: bool) -> Result<u32> {
    let claude = find_claude().ok_or_else(|| AppError::msg("Nie znaleziono 'claude' w PATH."))?;
    // --continue without a conversation in this folder ends claude at once (a new install, a
    // newly signed-in own account)
    let resume = resume && super::sessions::achaja_current(paths).is_some();
    let args = session_args(config, resume);
    spawn_console(&claude, &args, &paths.data, &session_env(paths, hidden), hidden)
}

#[cfg(windows)]
fn spawn_console(claude: &Path, args: &[String], cwd: &Path, env: &[(String, String)], hidden: bool) -> Result<u32> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, CREATE_NEW_CONSOLE, CREATE_UNICODE_ENVIRONMENT, PROCESS_INFORMATION, STARTF_USESHOWWINDOW,
        STARTUPINFOW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};

    let (app, line) = command_line(claude, args);
    let wide = |text: &str| text.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let app_w = app.as_deref().map(wide);
    let mut line_w = wide(&line);
    let cwd_w = wide(&cwd.to_string_lossy());
    let mut block: Vec<u16> = Vec::new();
    for (key, value) in env {
        block.extend(format!("{key}={value}").encode_utf16());
        block.push(0);
    }
    block.push(0);
    // SAFETY: zeroed plain structs; every buffer outlives the call; handles are closed.
    unsafe {
        let mut startup: STARTUPINFOW = std::mem::zeroed();
        startup.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        startup.dwFlags = STARTF_USESHOWWINDOW;
        startup.wShowWindow = (if hidden { SW_HIDE } else { SW_SHOWNORMAL }) as u16;
        let mut process: PROCESS_INFORMATION = std::mem::zeroed();
        let ok = CreateProcessW(
            app_w.as_ref().map_or(std::ptr::null(), |app| app.as_ptr()),
            line_w.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            CREATE_NEW_CONSOLE | CREATE_UNICODE_ENVIRONMENT,
            block.as_ptr() as *const std::ffi::c_void,
            cwd_w.as_ptr(),
            &startup,
            &mut process,
        );
        if ok == 0 {
            return Err(AppError::Console(format!(
                "claude: {}",
                std::io::Error::last_os_error()
            )));
        }
        CloseHandle(process.hThread);
        CloseHandle(process.hProcess);
        Ok(process.dwProcessId)
    }
}

/// macOS has no hidden console windows: the session always runs in the window's terminal.
#[cfg(not(windows))]
fn spawn_console(claude: &Path, args: &[String], cwd: &Path, env: &[(String, String)], _hidden: bool) -> Result<u32> {
    crate::console::spawn(claude, args, cwd, env)
}
