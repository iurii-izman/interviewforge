//! Milestone 7: mock STT transcript — partial/final stream events, status phases, SQLite upserts.
//! Runs on a background thread with a separate DB connection; uses the same channel payloads as real STT will.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager, State};
use uuid::Uuid;

use crate::db::{Db, NewTranscriptChunk, SessionStatus};
use crate::prompt_paths::PromptsRoot;
use crate::stream_events::{CostStreamEvent, StatusStreamEvent, TranscriptStreamEvent};
use crate::stream_hub::SharedStreamHub;

/// `StatusStreamEvent` detail — legacy idle token (still accepted by the UI). New exits use
/// [`MOCK_USER_STOPPED_DETAIL`] or [`MOCK_SCRIPT_ERROR_DETAIL`].
#[allow(dead_code)]
pub const MOCK_ENGINE_IDLE_DETAIL: &str = "mock_engine_idle";

/// `StatusStreamEvent` detail when the built-in scripted mock run **completed normally** (finite scenario, not a crash).
pub const MOCK_SCRIPT_FINISHED_DETAIL: &str = "mock_script_finished";

/// Cooperative stop: user pressed stop, pause, or cancel was observed between utterances.
pub const MOCK_USER_STOPPED_DETAIL: &str = "mock_user_stopped";

/// DB open failure, IPC/DB error during scripted emit, or other non-cancel abort.
pub const MOCK_SCRIPT_ERROR_DETAIL: &str = "mock_script_error";

#[derive(Clone)]
pub struct MockTranscriptState {
    cancel: Arc<AtomicBool>,
    running: Arc<Mutex<bool>>,
}

impl Default for MockTranscriptState {
    fn default() -> Self {
        Self {
            cancel: Arc::new(AtomicBool::new(false)),
            running: Arc::new(Mutex::new(false)),
        }
    }
}

impl MockTranscriptState {
    pub fn is_running(&self) -> Result<bool, String> {
        let g = self
            .running
            .lock()
            .map_err(|_| "mock state lock poisoned".to_string())?;
        Ok(*g)
    }

    pub fn request_stop(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
}

fn send_status(
    s: &tauri::ipc::Channel<StatusStreamEvent>,
    phase: &str,
    detail: Option<&str>,
) -> Result<(), String> {
    s.send(StatusStreamEvent::Phase {
        phase: phase.into(),
        detail: detail.map(String::from),
        provider: Some("mock_stt".into()),
        model: Some("mock-transcript-engine".into()),
    })
    .map_err(|e| e.to_string())
}

fn log_mock_line(message: impl AsRef<str>) {
    eprintln!("[mock] {}", message.as_ref());
}

fn send_mock_exit(
    s: &tauri::ipc::Channel<StatusStreamEvent>,
    detail: &'static str,
    log: impl AsRef<str>,
) -> Result<(), String> {
    log_mock_line(log.as_ref());
    send_status(s, "listening", Some(detail))
}

struct RunningGuard {
    running: Arc<Mutex<bool>>,
}

impl Drop for RunningGuard {
    fn drop(&mut self) {
        if let Ok(mut g) = self.running.lock() {
            *g = false;
        }
        // next start() will reset cancel in command handler
    }
}

fn sleep_or_cancel(cancel: &AtomicBool, ms: u64) {
    let step = 50;
    let mut left = ms;
    while left > 0 {
        if cancel.load(Ordering::SeqCst) {
            return;
        }
        thread::sleep(Duration::from_millis(step.min(left)));
        left = left.saturating_sub(step);
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_partial_final(
    db: &Db,
    t: &tauri::ipc::Channel<TranscriptStreamEvent>,
    c: Option<&tauri::ipc::Channel<CostStreamEvent>>,
    cancel: &AtomicBool,
    session_id: &str,
    chunk_id: &str,
    speaker: &str,
    partial: &str,
    final_text: &str,
    start_sec: f64,
    end_sec: f64,
    prompts_dir: &std::path::Path,
) -> Result<bool, String> {
    if cancel.load(Ordering::SeqCst) {
        return Ok(false);
    }

    t.send(TranscriptStreamEvent::PartialChunk {
        session_id: session_id.into(),
        chunk_id: chunk_id.into(),
        speaker: speaker.into(),
        text: partial.into(),
        start_sec,
        end_sec: start_sec + 0.1,
    })
    .map_err(|e| e.to_string())?;

    db.transcript_chunk_upsert_stream_chunk(
        chunk_id,
        NewTranscriptChunk {
            session_id: session_id.into(),
            speaker: speaker.into(),
            text: partial.into(),
            start_sec,
            end_sec: start_sec + 0.1,
            is_partial: true,
        },
    )
    .map_err(|e| e.to_string())?;

    sleep_or_cancel(cancel, 140);
    if cancel.load(Ordering::SeqCst) {
        return Ok(false);
    }

    t.send(TranscriptStreamEvent::FinalChunk {
        session_id: session_id.into(),
        chunk_id: chunk_id.into(),
        speaker: speaker.into(),
        text: final_text.into(),
        start_sec,
        end_sec,
    })
    .map_err(|e| e.to_string())?;

    db.transcript_chunk_upsert_stream_chunk(
        chunk_id,
        NewTranscriptChunk {
            session_id: session_id.into(),
            speaker: speaker.into(),
            text: final_text.into(),
            start_sec,
            end_sec,
            is_partial: false,
        },
    )
    .map_err(|e| e.to_string())?;

    let stage_c = crate::litellm::LitellmStageC {
        prompts_dir: prompts_dir.to_path_buf(),
    };
    if let Err(e) = crate::question_detector::on_final_chunk(
        db, t, c, session_id, chunk_id, final_text, speaker, &stage_c,
    ) {
        eprintln!("mock transcript: question detector: {e}");
    }

    Ok(true)
}

fn run_mock_loop(
    session_id: String,
    prompts_dir: std::path::PathBuf,
    t: tauri::ipc::Channel<TranscriptStreamEvent>,
    s: tauri::ipc::Channel<StatusStreamEvent>,
    c: Option<tauri::ipc::Channel<CostStreamEvent>>,
    cancel: Arc<AtomicBool>,
    running: Arc<Mutex<bool>>,
) {
    let _guard = RunningGuard {
        running: running.clone(),
    };

    let db = match Db::open_default_path() {
        Ok(d) => d,
        Err(e) => {
            let _ = send_mock_exit(
                &s,
                MOCK_SCRIPT_ERROR_DETAIL,
                &format!("exit=error reason=open_default_path err={e}"),
            );
            return;
        }
    };

    let _ = send_status(&s, "recording", Some("mock capture"));

    // Utterance 1
    let id1 = Uuid::new_v4().to_string();
    match emit_partial_final(
        &db,
        &t,
        c.as_ref(),
        &cancel,
        &session_id,
        &id1,
        "interviewer",
        "Расскажите",
        "Расскажите про самый сложный проект в вашей карьере.",
        0.0,
        2.4,
        &prompts_dir,
    ) {
        Ok(true) => {}
        Ok(false) => {
            let _ = send_mock_exit(&s, MOCK_USER_STOPPED_DETAIL, "exit=user_stopped reason=cancel_during_utterance_1");
            return;
        }
        Err(e) => {
            let _ = send_mock_exit(
                &s,
                MOCK_SCRIPT_ERROR_DETAIL,
                &format!("exit=error reason=utterance_1 err={e}"),
            );
            return;
        }
    }

    sleep_or_cancel(&cancel, 180);
    if cancel.load(Ordering::SeqCst) {
        let _ = send_mock_exit(&s, MOCK_USER_STOPPED_DETAIL, "exit=user_stopped reason=cancel_after_utterance_1");
        return;
    }

    let _ = send_status(&s, "listening", Some("mock between utterances"));

    // Utterance 2
    let id2 = Uuid::new_v4().to_string();
    match emit_partial_final(
        &db,
        &t,
        c.as_ref(),
        &cancel,
        &session_id,
        &id2,
        "interviewer",
        "Как вы",
        "Как вы расставляли приоритеты, когда сроки сдвигались?",
        2.5,
        5.0,
        &prompts_dir,
    ) {
        Ok(true) => {}
        Ok(false) => {
            let _ = send_mock_exit(&s, MOCK_USER_STOPPED_DETAIL, "exit=user_stopped reason=cancel_during_utterance_2");
            return;
        }
        Err(e) => {
            let _ = send_mock_exit(
                &s,
                MOCK_SCRIPT_ERROR_DETAIL,
                &format!("exit=error reason=utterance_2 err={e}"),
            );
            return;
        }
    }

    sleep_or_cancel(&cancel, 120);
    if cancel.load(Ordering::SeqCst) {
        let _ = send_mock_exit(&s, MOCK_USER_STOPPED_DETAIL, "exit=user_stopped reason=cancel_after_utterance_2");
        return;
    }

    // Simulated reconnect
    let _ = send_status(&s, "reconnecting", Some("mock STT reconnect"));
    sleep_or_cancel(&cancel, 400);
    if cancel.load(Ordering::SeqCst) {
        let _ = send_mock_exit(&s, MOCK_USER_STOPPED_DETAIL, "exit=user_stopped reason=cancel_during_reconnect_pause");
        return;
    }
    let _ = send_status(&s, "listening", Some("mock STT resumed"));

    // Utterance 3 (candidate)
    let id3 = Uuid::new_v4().to_string();
    match emit_partial_final(
        &db,
        &t,
        c.as_ref(),
        &cancel,
        &session_id,
        &id3,
        "candidate",
        "Ну",
        "Ну, мы пересобрали бэклог и договорились о новой дате с заказчиком.",
        5.2,
        8.5,
        &prompts_dir,
    ) {
        Ok(true) => {}
        Ok(false) => {
            let _ = send_mock_exit(&s, MOCK_USER_STOPPED_DETAIL, "exit=user_stopped reason=cancel_during_utterance_3");
            return;
        }
        Err(e) => {
            let _ = send_mock_exit(
                &s,
                MOCK_SCRIPT_ERROR_DETAIL,
                &format!("exit=error reason=utterance_3 err={e}"),
            );
            return;
        }
    }

    if let Some(ref ch) = c {
        let _ = ch.send(CostStreamEvent::LineItem {
            session_id: session_id.clone(),
            amount_usd: 0.0001,
            event_type: "stt_mock".into(),
            provider: "mock_stt".into(),
            model: "mock-transcript-engine".into(),
        });
        let _ = ch.send(CostStreamEvent::SessionTotal {
            session_id: session_id.clone(),
            total_usd: 0.0001,
            currency: "USD".into(),
        });
    }

    log_mock_line("exit=finished reason=script_complete");
    let _ = send_status(&s, "listening", Some(MOCK_SCRIPT_FINISHED_DETAIL));
}

/// Starts the mock engine if channels are registered and session exists. Spawns a background thread.
#[tauri::command(rename_all = "camelCase")]
pub fn mock_transcript_engine_start(
    app: AppHandle,
    hub: State<'_, SharedStreamHub>,
    db: State<'_, std::sync::Mutex<crate::db::Db>>,
    mock: State<'_, MockTranscriptState>,
    session_id: String,
) -> Result<(), String> {
    let prompts_dir = app.state::<PromptsRoot>().0.clone();
    let sid = session_id.trim().to_string();
    if sid.is_empty() {
        return Err("Укажите id сессии.".into());
    }

    if let Some(dg) = app.try_state::<crate::deepgram_stt::DeepgramSttState>() {
        if dg.is_running().unwrap_or(false) {
            return Err("Сначала остановите Deepgram STT.".into());
        }
    }

    {
        let g = mock
            .running
            .lock()
            .map_err(|_| "mock state lock poisoned".to_string())?;
        if *g {
            return Err("Mock-транскрипт уже запущен.".into());
        }
    }

    {
        let db = db.lock().map_err(|_| "db lock poisoned".to_string())?;
        let mut sess = db
            .session_get(&sid)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Сессия не найдена.".to_string())?;
        sess.status = SessionStatus::Live;
        db.session_update(&sess).map_err(|e| e.to_string())?;
    }

    let snapshot = {
        let g = hub
            .lock()
            .map_err(|_| "stream hub lock poisoned".to_string())?;
        MockSnapshot {
            t: g.transcript.clone(),
            s: g.status.clone(),
            c: g.cost.clone(),
        }
    };

    let t = snapshot
        .t
        .ok_or_else(|| "Канал transcript не зарегистрирован.".to_string())?;
    let s = snapshot
        .s
        .ok_or_else(|| "Канал status не зарегистрирован.".to_string())?;

    let c = snapshot.c;

    {
        let mut g = mock
            .running
            .lock()
            .map_err(|_| "mock state lock poisoned".to_string())?;
        if *g {
            return Err("Mock-транскрипт уже запущен.".into());
        }
        *g = true;
    }

    mock.cancel.store(false, Ordering::SeqCst);

    let cancel = mock.cancel.clone();
    let running = mock.running.clone();

    thread::spawn(move || {
        run_mock_loop(sid, prompts_dir, t, s, c, cancel, running);
    });

    Ok(())
}

/// Requests cooperative stop of the mock engine (checked between utterances and sleeps).
#[tauri::command(rename_all = "camelCase")]
pub fn mock_transcript_engine_stop(mock: State<'_, MockTranscriptState>) -> Result<(), String> {
    mock.request_stop();
    Ok(())
}

struct MockSnapshot {
    t: Option<tauri::ipc::Channel<TranscriptStreamEvent>>,
    s: Option<tauri::ipc::Channel<StatusStreamEvent>>,
    c: Option<tauri::ipc::Channel<CostStreamEvent>>,
}
