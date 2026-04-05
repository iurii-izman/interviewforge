//! Tauri commands: LiteLLM-backed fast hint, Deep Think, and stream + SQLite side effects.

use std::fs;
use std::sync::Mutex;

use serde::Deserialize;
use tauri::State;
use uuid::Uuid;

use crate::context_builder;
use crate::db::{Db, NewAiResponse, NewCostEvent, SessionStatus};
use crate::litellm::{
    post_chat_completion, split_hint_sections, ChatCompletionResult, ChatMessage, LlmHttpError,
    LlmRoutingSnapshot, PROVIDER_LITELLM,
};
use crate::observability::{on_llm_completed, on_llm_transport_failure, LlmObservation};
use crate::prompt_paths::PromptsRoot;
use crate::stream_events::{CostStreamEvent, HintStreamEvent, StatusStreamEvent};
use crate::stream_hub::SharedStreamHub;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmHintParams {
    pub session_id: String,
    pub detected_question_id: String,
    pub deep_think: bool,
}

fn prompt_basename(logical_path: &str) -> String {
    logical_path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(logical_path)
        .trim()
        .to_string()
}

fn load_prompt_file(prompts_dir: &std::path::Path, basename: &str) -> Result<String, String> {
    if basename.is_empty()
        || basename.contains("..")
        || basename.contains('/')
        || basename.contains('\\')
    {
        return Err("Некорректное имя файла промпта.".into());
    }
    fs::read_to_string(prompts_dir.join(basename)).map_err(|e| e.to_string())
}

fn hint_failure_code(e: &LlmHttpError) -> &'static str {
    match e {
        LlmHttpError::CircuitOpen => "LITELLM_CIRCUIT_OPEN",
        LlmHttpError::InvalidCredentials(_) => "LITELLM_INVALID_CREDENTIALS",
        LlmHttpError::RateLimited(_) => "LITELLM_RATE_LIMITED",
        LlmHttpError::Timeout => "LITELLM_TIMEOUT",
        LlmHttpError::EmptyContent => "LITELLM_EMPTY_RESPONSE",
        LlmHttpError::Json(_) => "LITELLM_BAD_RESPONSE",
        LlmHttpError::HttpStatus { .. } => "LITELLM_HTTP_ERROR",
        LlmHttpError::Transport(_) => "LITELLM_TRANSPORT",
    }
}

fn hint_failure_user_message(e: &LlmHttpError) -> String {
    match e {
        LlmHttpError::CircuitOpen => {
            "Сервис подсказок временно остановлен после серии ошибок; подождите ~1 мин.".into()
        }
        LlmHttpError::InvalidCredentials(_) => "LiteLLM отклонил ключ или доступ (401/403).".into(),
        LlmHttpError::RateLimited(_) => "Превышен лимит запросов LiteLLM (429).".into(),
        LlmHttpError::Timeout => "Тайм-аут ответа LiteLLM.".into(),
        LlmHttpError::EmptyContent => "Модель вернула пустой текст.".into(),
        LlmHttpError::Json(_) => "Некорректный ответ LiteLLM (JSON).".into(),
        LlmHttpError::HttpStatus { status } => format!("Ошибка LiteLLM (HTTP {status})."),
        LlmHttpError::Transport(_) => "Сеть или транспорт до LiteLLM недоступны.".into(),
    }
}

fn strip_section_header(body: &str, header: &str) -> String {
    let t = body.trim();
    let h = header.to_ascii_lowercase();
    let tl = t.to_ascii_lowercase();
    if tl.starts_with(&h) {
        t[header.len()..]
            .trim_start_matches(|c: char| c == '\n' || c == '\r' || c.is_whitespace())
            .trim()
            .to_string()
    } else {
        t.to_string()
    }
}

/// Character chunks for incremental hint UX (same completion, split for display).
const HINT_STREAM_CHUNK_CHARS: usize = 44;

fn send_char_chunks(
    h: &tauri::ipc::Channel<HintStreamEvent>,
    session_id: &str,
    hint_id: &str,
    text: &str,
    kind: HintChunkKind,
) -> Result<(), String> {
    let chars: Vec<char> = text.chars().collect();
    for chunk in chars.chunks(HINT_STREAM_CHUNK_CHARS) {
        let s: String = chunk.iter().collect();
        if s.is_empty() {
            continue;
        }
        match kind {
            HintChunkKind::Answer => {
                h.send(HintStreamEvent::AnswerDelta {
                    session_id: session_id.into(),
                    hint_id: hint_id.into(),
                    delta: s,
                })
                .map_err(|e| e.to_string())?;
            }
            HintChunkKind::Advice => {
                h.send(HintStreamEvent::AdviceDelta {
                    session_id: session_id.into(),
                    hint_id: hint_id.into(),
                    delta: s,
                })
                .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum HintChunkKind {
    Answer,
    Advice,
}

fn send_hint_text_chunks(
    h: &tauri::ipc::Channel<HintStreamEvent>,
    session_id: &str,
    hint_id: &str,
    answer: &str,
    advice: &str,
) -> Result<(), String> {
    send_char_chunks(h, session_id, hint_id, answer, HintChunkKind::Answer)?;
    h.send(HintStreamEvent::SegmentComplete {
        session_id: session_id.into(),
        hint_id: hint_id.into(),
        segment: "answer".into(),
    })
    .map_err(|e| e.to_string())?;

    send_char_chunks(h, session_id, hint_id, advice, HintChunkKind::Advice)?;
    h.send(HintStreamEvent::SegmentComplete {
        session_id: session_id.into(),
        hint_id: hint_id.into(),
        segment: "advice".into(),
    })
    .map_err(|e| e.to_string())?;

    h.send(HintStreamEvent::HintComplete {
        session_id: session_id.into(),
        hint_id: hint_id.into(),
    })
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn run_hint_core(
    db: &Db,
    prompts_dir: &std::path::Path,
    snapshot: &LlmRoutingSnapshot,
    hub: &crate::stream_hub::StreamHub,
    params: &LlmHintParams,
) -> Result<String, String> {
    let sid = params.session_id.trim();
    let dqid = params.detected_question_id.trim();
    if sid.is_empty() || dqid.is_empty() {
        return Err("Укажите sessionId и detectedQuestionId.".into());
    }

    let session = db
        .session_get(sid)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Сессия не найдена.".to_string())?;
    let hint_ok = matches!(
        session.status,
        SessionStatus::Live | SessionStatus::Paused | SessionStatus::Draft
    );
    if !hint_ok {
        return Err(
            "Подсказка доступна для черновика, live или paused; завершённая сессия не подходит."
                .into(),
        );
    }

    let dq = db
        .detected_question_get(dqid)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Вопрос не найден.".to_string())?;
    if dq.session_id != sid {
        return Err("Вопрос не принадлежит этой сессии.".into());
    }

    let domain = db
        .domain_profile_get(&session.domain_profile_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Domain profile не найден.".to_string())?;

    let hint_template = load_prompt_file(prompts_dir, "hint.md")?;
    let domain_basename = prompt_basename(&domain.prompt_path);
    let domain_body = load_prompt_file(prompts_dir, &domain_basename).unwrap_or_else(|_| {
        format!("(файл домена «{domain_basename}» не прочитан — проверьте prompts/)")
    });

    let context_builder::AssembledUserContext { text: user, .. } =
        context_builder::build_hint_user_context(
            db,
            &session,
            dqid,
            &dq.normalized_text,
            params.deep_think,
        )
        .map_err(|e| e.to_string())?;

    let system =
        format!("{domain_body}\n\n---\nИнструкции live-подсказки (hint.md):\n{hint_template}");

    let model = if params.deep_think {
        &snapshot.deep_think_model
    } else {
        &snapshot.hint_model
    };
    let max_tokens = if params.deep_think { 2048 } else { 1024 };
    let temperature = if params.deep_think { 0.45 } else { 0.35 };

    let messages = [
        ChatMessage {
            role: "system",
            content: system.trim(),
        },
        ChatMessage {
            role: "user",
            content: &user,
        },
    ];

    let h = hub
        .hint
        .as_ref()
        .ok_or_else(|| "Канал hint не зарегистрирован.".to_string())?;
    let c = hub
        .cost
        .as_ref()
        .ok_or_else(|| "Канал cost не зарегистрирован.".to_string())?;
    let s = hub
        .status
        .as_ref()
        .ok_or_else(|| "Канал status не зарегистрирован.".to_string())?;

    let hint_id = Uuid::new_v4().to_string();
    h.send(HintStreamEvent::HintRunStarted {
        session_id: sid.into(),
        hint_id: hint_id.clone(),
        is_deep_think: params.deep_think,
    })
    .map_err(|e| e.to_string())?;

    s.send(StatusStreamEvent::Phase {
        phase: "thinking".into(),
        detail: Some(if params.deep_think {
            "litellm deep think".into()
        } else {
            "litellm fast hint".into()
        }),
        provider: Some(PROVIDER_LITELLM.into()),
        model: Some(model.clone()),
    })
    .map_err(|e| e.to_string())?;

    let completion = post_chat_completion(snapshot, model, &messages, max_tokens, temperature);
    let ChatCompletionResult {
        content,
        model_reported,
        prompt_tokens,
        completion_tokens,
        estimated_cost_usd,
    } = match completion {
        Ok(r) => r,
        Err(e) => {
            let path = if params.deep_think {
                "hint_deep"
            } else {
                "hint_fast"
            };
            on_llm_transport_failure(
                e.observability_kind(),
                Some(path),
                Some(hint_failure_code(&e)),
                Some(sid),
            );
            let code = hint_failure_code(&e);
            let _ = h.send(HintStreamEvent::HintFailed {
                session_id: sid.into(),
                hint_id: hint_id.clone(),
                code: code.into(),
            });
            let status_detail = match &e {
                LlmHttpError::CircuitOpen => "litellm circuit open".to_string(),
                LlmHttpError::InvalidCredentials(_) => "litellm invalid credentials".to_string(),
                LlmHttpError::RateLimited(_) => "litellm rate limited".to_string(),
                LlmHttpError::Timeout => "litellm timeout".to_string(),
                LlmHttpError::EmptyContent => "litellm empty response".to_string(),
                LlmHttpError::Json(_) => "litellm bad json".to_string(),
                LlmHttpError::HttpStatus { status } => format!("litellm http {status}"),
                LlmHttpError::Transport(_) => "litellm transport".to_string(),
            };
            let _ = s.send(StatusStreamEvent::Phase {
                phase: "listening".into(),
                detail: Some(status_detail),
                provider: Some(PROVIDER_LITELLM.into()),
                model: Some(model.clone()),
            });
            return Err(hint_failure_user_message(&e));
        }
    };

    let (raw_answer, raw_advice) = split_hint_sections(&content);
    let answer_text = strip_section_header(&raw_answer, "[ANSWER]");
    let advice_text = strip_section_header(&raw_advice, "[ADVICE]");

    send_hint_text_chunks(h, sid, &hint_id, &answer_text, &advice_text)?;

    let event_type = if params.deep_think {
        "llm_deep_think"
    } else {
        "llm_hint"
    };
    db.cost_event_insert(NewCostEvent {
        session_id: sid.into(),
        provider: PROVIDER_LITELLM.into(),
        model: model_reported.clone(),
        event_type: event_type.into(),
        amount_usd: estimated_cost_usd,
    })
    .map_err(|e| e.to_string())?;

    let total = db
        .cost_events_sum_usd_for_session(sid)
        .map_err(|e| e.to_string())?;
    c.send(CostStreamEvent::LineItem {
        session_id: sid.into(),
        amount_usd: estimated_cost_usd,
        event_type: event_type.into(),
        provider: PROVIDER_LITELLM.into(),
        model: model_reported.clone(),
    })
    .map_err(|e| e.to_string())?;
    c.send(CostStreamEvent::SessionTotal {
        session_id: sid.into(),
        total_usd: total,
        currency: "USD".into(),
    })
    .map_err(|e| e.to_string())?;

    db.ai_response_insert_with_id(
        &hint_id,
        NewAiResponse {
            detected_question_id: dqid.into(),
            provider: PROVIDER_LITELLM.into(),
            model: model_reported.clone(),
            answer_text: answer_text.clone(),
            advice_text: advice_text.clone(),
            is_deep_think: params.deep_think,
            prompt_tokens,
            completion_tokens,
            estimated_cost_usd,
        },
    )
    .map_err(|e| e.to_string())?;

    on_llm_completed(&LlmObservation {
        path_type: if params.deep_think {
            "hint_deep"
        } else {
            "hint_fast"
        },
        session_id: sid.into(),
        detected_question_id: Some(dqid.into()),
        correlation_id: Some(hint_id.clone()),
        provider: PROVIDER_LITELLM.into(),
        model: model_reported,
        prompt_tokens,
        completion_tokens,
        estimated_cost_usd,
    });

    s.send(StatusStreamEvent::Phase {
        phase: "listening".into(),
        detail: Some("litellm hint complete".into()),
        provider: Some(PROVIDER_LITELLM.into()),
        model: Some(model.clone()),
    })
    .map_err(|e| e.to_string())?;

    Ok(hint_id)
}

/// Runs a fast or Deep Think hint via LiteLLM, streams to the hint channel, persists `ai_response` + `cost_event`.
#[tauri::command(rename_all = "camelCase")]
pub fn llm_run_hint(
    prompts: State<'_, PromptsRoot>,
    hub: State<'_, SharedStreamHub>,
    db: State<'_, Mutex<Db>>,
    params: LlmHintParams,
) -> Result<String, String> {
    let snapshot = crate::litellm::load_routing_snapshot()?;
    let hub_snapshot = hub
        .lock()
        .map_err(|_| "stream hub lock poisoned".to_string())?
        .clone();

    let db = db.lock().map_err(|_| "db lock poisoned".to_string())?;
    run_hint_core(&db, &prompts.0, &snapshot, &hub_snapshot, &params)
}
