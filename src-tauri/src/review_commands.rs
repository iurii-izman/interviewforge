//! Session review bundle + markdown export (Milestone 14).

use std::sync::Mutex;

use tauri::State;

use crate::commands::UiError;
use crate::db::Db;
use crate::ipc_data::{
    AiResponseReviewDto, DetectedQuestionReviewDto, ReviewBundleDto, SessionDto,
    TranscriptChunkReviewDto,
};
use crate::review_analytics::compute_review_session_analytics;
use crate::review_markdown::render_review_markdown;

fn map_not_found() -> UiError {
    UiError {
        code: "NOT_FOUND".to_string(),
        message: "Сессия не найдена.".to_string(),
    }
}

fn build_review_bundle(db: &Db, session_id: &str) -> Result<ReviewBundleDto, UiError> {
    let sid = session_id.trim();
    if sid.is_empty() {
        return Err(UiError {
            code: "INVALID_SESSION".to_string(),
            message: "Укажите идентификатор сессии.".to_string(),
        });
    }

    let session_row = db
        .session_get(sid)
        .map_err(map_db_err)?
        .ok_or_else(map_not_found)?;
    let session = SessionDto::from(session_row.clone());

    let profile_name = db
        .profile_get(&session_row.profile_id)
        .map_err(map_db_err)?
        .map(|p| p.name)
        .unwrap_or_else(|| "(профиль не найден)".to_string());

    let domain_name = db
        .domain_profile_get(&session_row.domain_profile_id)
        .map_err(map_db_err)?
        .map(|d| d.name)
        .unwrap_or_else(|| "(домен не найден)".to_string());

    let mut transcript: Vec<TranscriptChunkReviewDto> = db
        .transcript_chunks_list_for_session(sid)
        .map_err(map_db_err)?
        .into_iter()
        .map(Into::into)
        .collect();
    transcript.sort_by(|a, b| {
        a.start_sec
            .partial_cmp(&b.start_sec)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.created_at.cmp(&b.created_at))
    });

    let mut questions_raw = db
        .detected_questions_list_for_session(sid)
        .map_err(map_db_err)?;
    questions_raw.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    let mut questions = Vec::with_capacity(questions_raw.len());
    for q in questions_raw {
        let responses = db
            .ai_responses_list_for_detected_question(&q.id)
            .map_err(map_db_err)?
            .into_iter()
            .map(AiResponseReviewDto::from)
            .collect();
        questions.push(DetectedQuestionReviewDto {
            id: q.id,
            transcript_chunk_id: q.transcript_chunk_id,
            normalized_text: q.normalized_text,
            question_type: q.question_type,
            confidence: q.confidence,
            detection_stage: q.detection_stage,
            created_at: q.created_at,
            responses,
        });
    }

    let cost_events: Vec<_> = db
        .cost_events_list_for_session(sid)
        .map_err(map_db_err)?
        .into_iter()
        .map(Into::into)
        .collect();

    let cost_total_usd = db
        .cost_events_sum_usd_for_session(sid)
        .map_err(map_db_err)?;

    let analytics = compute_review_session_analytics(&transcript, &questions, &cost_events);

    Ok(ReviewBundleDto {
        session,
        profile_name,
        domain_name,
        transcript,
        questions,
        cost_events,
        cost_total_usd,
        analytics,
    })
}

fn map_db_err(e: crate::db::DbError) -> UiError {
    match e {
        crate::db::DbError::SchemaAhead(v) => UiError {
            code: "DB_SCHEMA_AHEAD".to_string(),
            message: format!(
                "Файл базы данных новее, чем эта версия приложения (версия схемы {v})."
            ),
        },
        crate::db::DbError::InvalidSessionStatus(s) => UiError {
            code: "INVALID_SESSION_STATUS".to_string(),
            message: format!("Некорректный статус сессии в базе: {s}"),
        },
        crate::db::DbError::Io(_) => UiError {
            code: "DB_IO".to_string(),
            message: "Не удалось получить доступ к файлу базы данных.".to_string(),
        },
        crate::db::DbError::Sqlite(ref err) => UiError {
            code: "DB_SQLITE".to_string(),
            message: format!("Ошибка SQLite: {err}"),
        },
    }
}

#[tauri::command(rename_all = "camelCase")]
pub fn review_bundle_for_session(
    state: State<'_, Mutex<Db>>,
    session_id: String,
) -> Result<ReviewBundleDto, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    build_review_bundle(&db, &session_id)
}

#[tauri::command(rename_all = "camelCase")]
pub fn review_export_markdown(
    state: State<'_, Mutex<Db>>,
    session_id: String,
) -> Result<String, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let bundle = build_review_bundle(&db, &session_id)?;
    Ok(render_review_markdown(&bundle))
}
