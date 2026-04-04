//! Practice mode: persist typed questions as transcript + `detected_question`, then reuse `llm_run_hint`.

use std::sync::Mutex;

use serde::Deserialize;
use tauri::State;

use crate::db::{Db, NewDetectedQuestion, NewTranscriptChunk, SessionStatus};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PracticeRegisterTypedQuestionParams {
    pub session_id: String,
    pub question_text: String,
}

/// Inserts a synthetic final transcript line and a `detected_question` row so `llm_run_hint` can run
/// with the same context builder and `hint.md` stack as Live (no separate prompt pipeline).
#[tauri::command(rename_all = "camelCase")]
pub fn practice_register_typed_question(
    db: State<'_, Mutex<Db>>,
    params: PracticeRegisterTypedQuestionParams,
) -> Result<String, String> {
    let sid = params.session_id.trim();
    let q = params.question_text.trim();
    if sid.is_empty() {
        return Err("Укажите sessionId.".into());
    }
    if q.is_empty() {
        return Err("Введите текст вопроса.".into());
    }

    let db = db.lock().map_err(|_| "db lock poisoned".to_string())?;

    let session = db
        .session_get(sid)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Сессия не найдена.".to_string())?;

    if matches!(session.status, SessionStatus::Ended) {
        return Err("Сессия завершена — создайте новый черновик в базе знаний.".into());
    }

    let chunk_id = db
        .transcript_chunk_insert(NewTranscriptChunk {
            session_id: sid.to_string(),
            speaker: "practice".to_string(),
            text: q.to_string(),
            start_sec: 0.0,
            end_sec: 0.0,
            is_partial: false,
        })
        .map_err(|e| e.to_string())?;

    let dq_id = db
        .detected_question_insert(NewDetectedQuestion {
            session_id: sid.to_string(),
            transcript_chunk_id: chunk_id,
            normalized_text: q.to_string(),
            question_type: "Practice".to_string(),
            confidence: 1.0,
            detection_stage: "typed".to_string(),
        })
        .map_err(|e| e.to_string())?;

    Ok(dq_id)
}
