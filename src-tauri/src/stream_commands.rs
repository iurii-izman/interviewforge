use std::thread;
use std::time::Duration;

use serde::Deserialize;
use tauri::ipc::JavaScriptChannelId;
use tauri::{State, WebviewWindow};

use crate::stream_events::{
    CostStreamEvent, HintStreamEvent, StatusStreamEvent, TranscriptStreamEvent,
};
use crate::stream_hub::SharedStreamHub;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterStreamChannelsDto {
    pub transcript: JavaScriptChannelId,
    pub hint: JavaScriptChannelId,
    pub cost: JavaScriptChannelId,
    pub status: JavaScriptChannelId,
}

/// Binds four JS `Channel` instances to the backend for transcript / hint / cost / status streams.
#[tauri::command(rename_all = "camelCase")]
pub fn register_stream_channels(
    window: WebviewWindow,
    hub: State<'_, SharedStreamHub>,
    dto: RegisterStreamChannelsDto,
) -> Result<(), String> {
    let webview = window.as_ref().clone();
    let mut g = hub
        .lock()
        .map_err(|_| "stream hub lock poisoned".to_string())?;
    g.transcript = Some(dto.transcript.channel_on(webview.clone()));
    g.hint = Some(dto.hint.channel_on(webview.clone()));
    g.cost = Some(dto.cost.channel_on(webview.clone()));
    g.status = Some(dto.status.channel_on(webview));
    Ok(())
}

/// Drops all stream channel endpoints (stops sending to the previous JS callbacks).
#[tauri::command(rename_all = "camelCase")]
pub fn clear_stream_channels(hub: State<'_, SharedStreamHub>) -> Result<(), String> {
    let mut g = hub
        .lock()
        .map_err(|_| "stream hub lock poisoned".to_string())?;
    *g = crate::stream_hub::StreamHub::default();
    Ok(())
}

/// Emits a small deterministic sequence for UI wiring tests (no STT/LLM/SQLite).
#[tauri::command(rename_all = "camelCase")]
pub fn stream_emit_demo_fixture(hub: State<'_, SharedStreamHub>) -> Result<(), String> {
    let snapshot = {
        let g = hub
            .lock()
            .map_err(|_| "stream hub lock poisoned".to_string())?;
        StreamSnapshot {
            t: g.transcript.clone(),
            h: g.hint.clone(),
            c: g.cost.clone(),
            s: g.status.clone(),
        }
    };

    let t = snapshot
        .t
        .ok_or_else(|| "transcript channel not registered".to_string())?;
    let h = snapshot
        .h
        .ok_or_else(|| "hint channel not registered".to_string())?;
    let c = snapshot
        .c
        .ok_or_else(|| "cost channel not registered".to_string())?;
    let s = snapshot
        .s
        .ok_or_else(|| "status channel not registered".to_string())?;

    let session_id = "demo-session".to_string();
    let hint_id = "demo-hint".to_string();
    let chunk_id = "demo-chunk-1".to_string();

    let send_phase = |phase: &str,
                      detail: Option<&str>,
                      prov: Option<&str>,
                      model: Option<&str>|
     -> Result<(), String> {
        s.send(StatusStreamEvent::Phase {
            phase: phase.into(),
            detail: detail.map(String::from),
            provider: prov.map(String::from),
            model: model.map(String::from),
        })
        .map_err(|e| e.to_string())
    };

    send_phase(
        "listening",
        Some("fixture"),
        Some("litellm"),
        Some("claude-haiku-4-5-20251001"),
    )?;

    t.send(TranscriptStreamEvent::PartialChunk {
        session_id: session_id.clone(),
        chunk_id: chunk_id.clone(),
        speaker: "interviewer".into(),
        text: "Tell me about a time".into(),
        start_sec: 0.0,
        end_sec: 0.5,
    })
    .map_err(|e| e.to_string())?;

    thread::sleep(Duration::from_millis(120));

    t.send(TranscriptStreamEvent::FinalChunk {
        session_id: session_id.clone(),
        chunk_id: chunk_id.clone(),
        speaker: "interviewer".into(),
        text: "Tell me about a time you handled conflict.".into(),
        start_sec: 0.0,
        end_sec: 1.2,
    })
    .map_err(|e| e.to_string())?;

    t.send(TranscriptStreamEvent::QuestionDetected {
        session_id: session_id.clone(),
        chunk_id: chunk_id.clone(),
        detected_question_id: "demo-detected-question".into(),
        normalized_text: "Tell me about a time you handled conflict.".into(),
        confidence: 0.86,
        detection_stage: "B".into(),
        question_type: "behavioral".into(),
    })
    .map_err(|e| e.to_string())?;

    send_phase(
        "thinking",
        None,
        Some("litellm"),
        Some("claude-haiku-4-5-20251001"),
    )?;

    h.send(HintStreamEvent::HintRunStarted {
        session_id: session_id.clone(),
        hint_id: hint_id.clone(),
        is_deep_think: false,
    })
    .map_err(|e| e.to_string())?;

    h.send(HintStreamEvent::AnswerDelta {
        session_id: session_id.clone(),
        hint_id: hint_id.clone(),
        delta: "• ".into(),
    })
    .map_err(|e| e.to_string())?;
    h.send(HintStreamEvent::AnswerDelta {
        session_id: session_id.clone(),
        hint_id: hint_id.clone(),
        delta: "STAR: кратко ситуация → действие → результат.\n".into(),
    })
    .map_err(|e| e.to_string())?;

    h.send(HintStreamEvent::SegmentComplete {
        session_id: session_id.clone(),
        hint_id: hint_id.clone(),
        segment: "answer".into(),
    })
    .map_err(|e| e.to_string())?;

    h.send(HintStreamEvent::AdviceDelta {
        session_id: session_id.clone(),
        hint_id: hint_id.clone(),
        delta: "Говори медленнее в части Result.".into(),
    })
    .map_err(|e| e.to_string())?;

    h.send(HintStreamEvent::SegmentComplete {
        session_id: session_id.clone(),
        hint_id: hint_id.clone(),
        segment: "advice".into(),
    })
    .map_err(|e| e.to_string())?;

    h.send(HintStreamEvent::HintComplete {
        session_id: session_id.clone(),
        hint_id: hint_id.clone(),
    })
    .map_err(|e| e.to_string())?;

    c.send(CostStreamEvent::LineItem {
        session_id: session_id.clone(),
        amount_usd: 0.0004,
        event_type: "llm_hint".into(),
        provider: "litellm".into(),
        model: "claude-haiku-4-5-20251001".into(),
    })
    .map_err(|e| e.to_string())?;

    c.send(CostStreamEvent::SessionTotal {
        session_id: session_id.clone(),
        total_usd: 0.0012,
        currency: "USD".into(),
    })
    .map_err(|e| e.to_string())?;

    send_phase(
        "listening",
        Some("fixture complete"),
        Some("litellm"),
        Some("claude-haiku-4-5-20251001"),
    )?;

    Ok(())
}

struct StreamSnapshot {
    t: Option<tauri::ipc::Channel<TranscriptStreamEvent>>,
    h: Option<tauri::ipc::Channel<HintStreamEvent>>,
    c: Option<tauri::ipc::Channel<CostStreamEvent>>,
    s: Option<tauri::ipc::Channel<StatusStreamEvent>>,
}
