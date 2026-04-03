mod commands;
mod credentials;
mod settings;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::load_app_settings,
            commands::save_app_settings,
            commands::credential_present,
            commands::save_credential,
            commands::delete_credential,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
