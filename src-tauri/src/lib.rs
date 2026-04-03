mod commands;
mod credentials;
mod data_commands;
pub mod db;
mod ipc_data;
mod settings;
mod stream_commands;
mod stream_events;
mod stream_hub;

use std::sync::Mutex;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db = db::Db::open_default_path().map_err(|e| {
                std::io::Error::other(format!(
                    "InterviewForge: не удалось открыть базу данных: {e}"
                ))
            })?;
            app.manage(Mutex::new(db));
            app.manage(Mutex::new(stream_hub::StreamHub::default()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_app_settings,
            commands::save_app_settings,
            commands::credential_present,
            commands::save_credential,
            commands::delete_credential,
            data_commands::list_profiles,
            data_commands::get_profile,
            data_commands::create_profile,
            data_commands::update_profile,
            data_commands::delete_profile,
            data_commands::list_story_cards,
            data_commands::get_story_card,
            data_commands::create_story_card,
            data_commands::update_story_card,
            data_commands::delete_story_card,
            data_commands::list_cheatsheets,
            data_commands::get_cheatsheet,
            data_commands::create_cheatsheet,
            data_commands::update_cheatsheet,
            data_commands::delete_cheatsheet,
            data_commands::list_domain_profiles,
            data_commands::create_domain_profile_custom,
            data_commands::delete_domain_profile_custom,
            data_commands::create_session_draft,
            data_commands::list_sessions_for_profile,
            stream_commands::register_stream_channels,
            stream_commands::clear_stream_channels,
            stream_commands::stream_emit_demo_fixture,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
