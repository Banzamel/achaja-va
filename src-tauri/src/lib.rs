//! Achaja's window: wiring of the core (achaja-core: listener, voice, Claude session, mail...) to
//! Tauri commands, the tray, the windows and the updater. No assistant logic lives here.

mod commands;
mod host;
mod launch;
mod tray;
mod updater;
mod window;

use commands::{agents, assistant, bridge, claude, integrations, look, plan, settings, system, tasks};

pub fn run(args: &[String]) {
    let Some(start) = launch::prepare(args) else { return };
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(start.state.clone())
        .setup(move |app| Ok(launch::setup(app, &start)?))
        .on_window_event(window::on_event)
        .invoke_handler(tauri::generate_handler![
            assistant::app_info,
            assistant::tick,
            assistant::request,
            assistant::set_paused,
            assistant::set_muted,
            assistant::chat_history,
            assistant::toggle_console,
            assistant::repeat_last,
            assistant::restart_listener,
            assistant::set_terminal_open,
            assistant::quit,
            assistant::hide_window,
            assistant::minimize_window,
            assistant::tray_texts,
            agents::agents_list,
            agents::agent_log,
            agents::agent_stop,
            agents::agent_remove,
            agents::agent_conversations,
            agents::agent_send,
            agents::agent_console,
            plan::plan_items,
            plan::plan_detail,
            plan::plan_remove,
            plan::plan_run,
            plan::plan_pause,
            tasks::tasks_list,
            tasks::tasks_add,
            tasks::tasks_update,
            tasks::tasks_remove,
            claude::claude_account,
            claude::claude_login,
            claude::claude_usage,
            claude::claude_stats,
            claude::claude_projects,
            claude::claude_sessions,
            claude::claude_delete,
            claude::claude_clean_preview,
            claude::claude_clean,
            claude::claude_open_dir,
            settings::settings_load,
            settings::settings_save,
            settings::audio_devices,
            settings::cast_discover,
            settings::mail_test,
            settings::ha_test,
            settings::ha_phones,
            settings::phone_connectors,
            settings::phone_overview,
            settings::model_status,
            settings::model_download,
            system::edit_config,
            system::backup_now,
            system::open_backups,
            system::open_url,
            system::update_check,
            system::update_install,
            integrations::integrations,
            integrations::mcp_save,
            integrations::mcp_remove,
            integrations::mcp_enable,
            integrations::session_restart,
            integrations::connector_switch,
            integrations::news_overview,
            integrations::today_refresh,
            integrations::jira_board,
            integrations::jira_board_refresh,
            integrations::jira_change,
            integrations::issue_dossier,
            bridge::bridge_status,
            look::look_info,
            look::set_theme,
            look::wallpaper_bytes,
        ])
        .build(tauri::generate_context!());
    match result {
        Ok(app) => app.run(window::on_run_event),
        Err(error) => window::fatal::show(&format!("Achaja could not start: {error}")),
    }
}
