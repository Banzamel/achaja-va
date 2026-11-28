//! The icon in the notification area: show the window, talk, pause or resume listening, settings,
//! quit.
//! The labels come from the window (translated) through set_texts.

use std::sync::Arc;

use achaja_core::listener::Request;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::host::AppState;

pub const ID: &str = "main";

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Texts {
    pub show: String,
    pub talk: String,
    pub pause: String,
    pub resume: String,
    pub settings: String,
    pub quit: String,
}

fn menu(app: &AppHandle, texts: &Texts, paused: bool) -> tauri::Result<Menu<tauri::Wry>> {
    let show = MenuItem::with_id(app, "show", &texts.show, true, None::<&str>)?;
    let talk = MenuItem::with_id(app, "talk", &texts.talk, true, None::<&str>)?;
    let pause = MenuItem::with_id(
        app,
        "pause",
        if paused { &texts.resume } else { &texts.pause },
        true,
        None::<&str>,
    )?;
    let settings = MenuItem::with_id(app, "settings", &texts.settings, true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", &texts.quit, true, None::<&str>)?;
    Menu::with_items(app, &[&show, &talk, &pause, &settings, &separator, &quit])
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    // Polish until the window sends its translated labels
    let texts = Texts {
        show: "Pokaż okno".into(),
        talk: "Mów".into(),
        pause: "Wstrzymaj nasłuch".into(),
        resume: "Wznów nasłuch".into(),
        settings: "Ustawienia".into(),
        quit: "Zakończ".into(),
    };
    let mut builder = TrayIconBuilder::with_id(ID)
        .tooltip("Achaja")
        .menu(&menu(app, &texts, false)?)
        .show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder
        .on_menu_event(|app, event| {
            let app_state = app.state::<Arc<AppState>>();
            match event.id().as_ref() {
                "show" => crate::window::main_window::show(app),
                "talk" => talk(&app_state),
                "pause" => {
                    if let Some(bridge) = app_state.bridge() {
                        bridge
                            .paused
                            .store(!bridge.paused(), std::sync::atomic::Ordering::Relaxed);
                    }
                }
                "settings" => crate::window::open_settings(app),
                "quit" => crate::commands::assistant::quit_app(app, &app_state, false),
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::window::main_window::show(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// Talk: starts a recording, or sends the one in progress.
pub fn talk(app_state: &AppState) {
    if let Some(bridge) = app_state.bridge() {
        bridge.request(if bridge.state() == "recording" {
            Request::Send
        } else {
            Request::Record
        });
    }
}

pub fn set_texts(app: &AppHandle, texts: &Texts, paused: bool) {
    let Some(tray) = app.tray_by_id(ID) else { return };
    if let Ok(menu) = menu(app, texts, paused) {
        let _ = tray.set_menu(Some(menu));
    }
}
