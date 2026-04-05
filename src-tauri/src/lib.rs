mod commands;
mod context_builder;
mod credentials;
mod data_commands;
pub mod db;
mod deepgram_stt;
mod ipc_data;
mod litellm;
mod llm_commands;
mod llm_reliability;
mod mock_transcript;
mod observability;
mod practice_commands;
mod prompt_commands;
mod prompt_paths;
mod question_detector;
mod review_analytics;
mod review_commands;
mod review_markdown;
mod retention_preset;
mod settings;
mod stream_commands;
mod stream_events;
mod stream_hub;
mod wasapi_loopback;

use std::path::PathBuf;
use std::sync::Mutex;

use tauri::Manager;

use crate::prompt_paths::PromptsRoot;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            crate::observability::init_runtime();

            let db = db::Db::open_default_path().map_err(|e| {
                std::io::Error::other(format!(
                    "InterviewForge: не удалось открыть базу данных: {e}"
                ))
            })?;
            app.manage(Mutex::new(db));
            app.manage(Mutex::new(stream_hub::StreamHub::default()));
            app.manage(deepgram_stt::DeepgramSttState::default());
            app.manage(mock_transcript::MockTranscriptState::default());

            let handle = app.handle().clone();
            let prompts_dir = prompt_paths::resolve_prompts_dir(&handle).unwrap_or_else(|e| {
                eprintln!("InterviewForge: prompts dir: {e}; using dev fallback");
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../prompts")
            });
            app.manage(PromptsRoot(prompts_dir));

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
            data_commands::update_session_notes,
            data_commands::update_session_retention,
            review_commands::review_bundle_for_session,
            review_commands::review_export_markdown,
            stream_commands::register_stream_channels,
            stream_commands::clear_stream_channels,
            stream_commands::stream_emit_demo_fixture,
            prompt_commands::list_prompt_files,
            prompt_commands::read_prompt_file,
            mock_transcript::mock_transcript_engine_start,
            mock_transcript::mock_transcript_engine_stop,
            deepgram_stt::deepgram_stt_start,
            deepgram_stt::deepgram_stt_stop,
            deepgram_stt::deepgram_stt_push_pcm,
            llm_commands::llm_run_hint,
            practice_commands::practice_register_typed_question,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
