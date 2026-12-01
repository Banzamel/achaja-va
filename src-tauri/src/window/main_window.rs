//! The main window, created here rather than in tauri.conf.json so its WebView2 profile lives in
//! data\webview instead of %LOCALAPPDATA%. Frameless with the shared title bar (macOS: the title
//! bar hidden under the page, full screen on a desktop of its own); size and place
//! are remembered in state\app_window.json.

use achaja_core::json::{read_value, write_json};
use serde_json::json;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use super::native_frame;
use crate::host::AppState;

pub const LABEL: &str = "main";
const LAYOUT: u64 = 5; // a new layout ignores geometry saved for the old one (5: sections + Today panel)
/// How much of a saved window must still lie on a monitor (pixels) for the place to be kept.
const ON_SCREEN_WIDTH: i64 = 200;
const ON_SCREEN_HEIGHT: i64 = 60;

pub fn create(app: &AppHandle, app_state: &AppState, visible: bool) -> tauri::Result<()> {
    let page = if visible {
        "index.html"
    } else {
        "index.html?minimized=1"
    };
    let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(page.into()))
        .title("Achaja")
        .inner_size(1240.0, 800.0)
        .min_inner_size(420.0, 560.0)
        .shadow(native_frame())
        .visible(false)
        .center()
        .data_directory(app_state.paths.webview());
    // macOS: a frame with the title bar hidden under the page, as full screen (a desktop of its
    // own) needs one; the traffic lights show only outside full screen
    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.decorations(false);
    let window = builder.build()?;
    restore_geometry(&window, app_state);
    // Achaja is a full-screen app: no window frame to resize, minimize and close are in its top bar
    fill_screen(&window);
    // shown by the page once its first frame is drawn (no white flash); hidden when --minimized
    app_state.visible.store(visible, std::sync::atomic::Ordering::Relaxed);
    if !visible {
        let _ = window.hide();
    }
    Ok(())
}

/// Windows: full screen over the taskbar.
#[cfg(not(target_os = "macos"))]
fn fill_screen(window: &WebviewWindow) {
    let _ = window.set_resizable(false);
    let _ = window.set_fullscreen(true);
}

/// macOS: full screen on a desktop of its own, as other apps do. A hidden window cannot go
/// full screen, so it waits until the page has shown it (or show() does it later).
#[cfg(target_os = "macos")]
fn fill_screen(window: &WebviewWindow) {
    const WAIT_STEP: std::time::Duration = std::time::Duration::from_millis(100);
    const WAIT_STEPS: u32 = 100;
    let window = window.clone();
    std::thread::spawn(move || {
        for _ in 0..WAIT_STEPS {
            if window.is_visible().unwrap_or(false) {
                let _ = window.set_fullscreen(true);
                return;
            }
            std::thread::sleep(WAIT_STEP);
        }
    });
}

/// The size and place saved for the current layout, when that place is still on a monitor.
fn restore_geometry(window: &WebviewWindow, app_state: &AppState) {
    let saved = read_value(&app_state.paths.state_file("app_window.json"));
    if saved["layout"].as_u64() != Some(LAYOUT) {
        return;
    }
    let (Some(x), Some(y), Some(width), Some(height)) = (
        saved["x"].as_i64(),
        saved["y"].as_i64(),
        saved["w"].as_u64(),
        saved["h"].as_u64(),
    ) else {
        return;
    };
    let on_screen = window.available_monitors().unwrap_or_default().iter().any(|monitor| {
        let (position, size) = (monitor.position(), monitor.size());
        x + ON_SCREEN_WIDTH > i64::from(position.x)
            && x < i64::from(position.x) + i64::from(size.width)
            && y + ON_SCREEN_HEIGHT > i64::from(position.y)
            && y < i64::from(position.y) + i64::from(size.height)
    });
    if on_screen {
        let _ = window.set_size(PhysicalSize::new(width as u32, height as u32));
        let _ = window.set_position(PhysicalPosition::new(x as i32, y as i32));
    }
}

pub fn save_geometry(app: &AppHandle, app_state: &AppState) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    let maximized = window.is_maximized().unwrap_or(false);
    let minimized = window.is_minimized().unwrap_or(false);
    if maximized || minimized || window.is_fullscreen().unwrap_or(false) {
        return;
    }
    if let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) {
        let _ = write_json(
            &app_state.paths.state_file("app_window.json"),
            &json!({"x": position.x, "y": position.y, "w": size.width, "h": size.height, "layout": LAYOUT}),
        );
    }
}

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        // macOS: a hidden window leaves its full-screen desktop
        #[cfg(target_os = "macos")]
        let _ = window.set_fullscreen(true);
    }
}

pub fn hide(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    #[cfg(target_os = "macos")]
    if window.is_fullscreen().unwrap_or(false) {
        return leave_full_screen_and_hide(window);
    }
    let _ = window.hide();
}

/// macOS: hidden in full screen, the window would leave a black desktop behind; hidden only after
/// the animation out of full screen has ended.
#[cfg(target_os = "macos")]
fn leave_full_screen_and_hide(window: WebviewWindow) {
    const WAIT_STEP: std::time::Duration = std::time::Duration::from_millis(100);
    const WAIT_STEPS: u32 = 20;
    // the animation's end, after the window reports it left full screen
    const SETTLE: std::time::Duration = std::time::Duration::from_millis(300);
    let _ = window.set_fullscreen(false);
    std::thread::spawn(move || {
        for _ in 0..WAIT_STEPS {
            if !window.is_fullscreen().unwrap_or(false) {
                break;
            }
            std::thread::sleep(WAIT_STEP);
        }
        std::thread::sleep(SETTLE);
        let _ = window.hide();
    });
}

/// In front of the user: shown and focused. Behind another app, on another desktop (macOS) or
/// minimized, notices come as desktop notifications instead of being spoken.
pub fn is_in_front(app: &AppHandle) -> bool {
    app.get_webview_window(LABEL)
        .is_some_and(|window| is_shown(&window) && window.is_focused().unwrap_or(false))
}

fn is_shown(window: &WebviewWindow) -> bool {
    window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false)
}

pub fn is_visible(app: &AppHandle) -> bool {
    app.get_webview_window(LABEL).is_some_and(|window| is_shown(&window))
}
