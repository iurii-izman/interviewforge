//! Deepgram streaming STT over WebSocket → `TranscriptStreamEvent` + SQLite upserts (Milestone 8).
//! Audio: optional Windows WASAPI loopback (`wasapi_loopback: true` on start) or `deepgram_stt_push_pcm` — same channel.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use std::{fs, io::Write};

use futures_util::{SinkExt, StreamExt};
use http::Uri;
use serde::Deserialize;
use serde_json::Value;
use tauri::{AppHandle, Manager, State};
use tokio::time::{interval, sleep};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::ClientRequestBuilder;
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

use crate::credentials::{self, CredentialSlot};
use crate::db::{Db, NewTranscriptChunk, SessionStatus};
use crate::prompt_paths::PromptsRoot;
use crate::settings;
use crate::stream_events::{CostStreamEvent, StatusStreamEvent, TranscriptStreamEvent};
use crate::stream_hub::SharedStreamHub;

/// Status `detail` when the Deepgram worker exits (success, cancel, or give up on reconnect).
pub const DEEPGRAM_SESSION_IDLE_DETAIL: &str = "deepgram_session_idle";

const DEEPGRAM_HOST: &str = "api.deepgram.com";
const MAX_CONNECT_ATTEMPTS: u32 = 3;
const BACKOFF_MS: &[u64] = &[1000, 2000, 4000];
const KEEPALIVE_SECS: u64 = 8;
const APP_SERVICE_DIR: &str = "com.interviewforge.app";
const DEEPGRAM_LOG_FILE: &str = "deepgram-runtime.log";

#[derive(Clone)]
pub struct DeepgramSttState {
    running: Arc<Mutex<bool>>,
    cancel: Arc<AtomicBool>,
    inner: Arc<Mutex<Option<DeepgramRunHandle>>>,
}

impl Default for DeepgramSttState {
    fn default() -> Self {
        Self {
            running: Arc::new(Mutex::new(false)),
            cancel: Arc::new(AtomicBool::new(false)),
            inner: Arc::new(Mutex::new(None)),
        }
    }
}

struct DeepgramRunHandle {
    audio_tx: tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
    join: thread::JoinHandle<()>,
    /// WASAPI loopback thread; joined before dropping `audio_tx` on stop.
    loopback_join: Option<thread::JoinHandle<()>>,
}

impl DeepgramSttState {
    pub fn is_running(&self) -> Result<bool, String> {
        let g = self
            .running
            .lock()
            .map_err(|_| "deepgram state lock poisoned".to_string())?;
        Ok(*g)
    }

    fn mark_running(&self, v: bool) -> Result<(), String> {
        let mut g = self
            .running
            .lock()
            .map_err(|_| "deepgram state lock poisoned".to_string())?;
        *g = v;
        Ok(())
    }

    pub fn request_stop(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
}

fn deepgram_log_path() -> Option<PathBuf> {
    let base = dirs::data_local_dir()?;
    Some(
        base.join(APP_SERVICE_DIR)
            .join("logs")
            .join(DEEPGRAM_LOG_FILE),
    )
}

fn log_deepgram(message: impl AsRef<str>) {
    let Some(path) = deepgram_log_path() else {
        eprintln!("deepgram log path unavailable: {}", message.as_ref());
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let line = format!(
        "{} [deepgram] {}\n",
        chrono::Utc::now().to_rfc3339(),
        message.as_ref()
    );
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(line.as_bytes());
    }
    eprintln!("[deepgram] {}", message.as_ref());
}

fn send_status(
    s: &tauri::ipc::Channel<StatusStreamEvent>,
    phase: &str,
    detail: Option<&str>,
    model: Option<&str>,
) -> Result<(), String> {
    s.send(StatusStreamEvent::Phase {
        phase: phase.into(),
        detail: detail.map(String::from),
        provider: Some("deepgram".into()),
        model: model.map(String::from),
    })
    .map_err(|e| e.to_string())
}

fn send_idle(s: &tauri::ipc::Channel<StatusStreamEvent>) -> Result<(), String> {
    send_status(
        s,
        "listening",
        Some(DEEPGRAM_SESSION_IDLE_DETAIL),
        Some("nova-3"),
    )
}

fn build_listen_request(
    api_key: &str,
    language_setting: &str,
) -> Result<http::Request<()>, String> {
    let lang = match language_setting.trim().to_lowercase().as_str() {
        "en" => "en-US",
        "ru" => "ru",
        _ => "multi",
    };
    let uri_str = format!(
        "wss://{DEEPGRAM_HOST}/v1/listen?encoding=linear16&sample_rate=16000&channels=1&model=nova-3&interim_results=true&punctuate=true&smart_format=true&language={lang}"
    );
    let uri: Uri = uri_str
        .parse()
        .map_err(|e: http::uri::InvalidUri| e.to_string())?;
    ClientRequestBuilder::new(uri)
        .with_header("Authorization", format!("Token {}", api_key.trim()))
        .into_client_request()
        .map_err(|e| e.to_string())
}

#[derive(Deserialize)]
struct DgResults {
    #[serde(rename = "type")]
    msg_type: String,
    is_final: Option<bool>,
    start: Option<f64>,
    duration: Option<f64>,
    channel: Option<DgChannel>,
}

#[derive(Deserialize)]
struct DgChannel {
    alternatives: Vec<DgAlt>,
}

#[derive(Deserialize)]
struct DgAlt {
    transcript: String,
}

async fn persist_chunk(
    stream_chunk_id: &str,
    session_id: &str,
    speaker: &str,
    text: &str,
    start_sec: f64,
    end_sec: f64,
    is_partial: bool,
) -> Result<(), String> {
    let path = crate::db::default_database_path().map_err(|e| e.to_string())?;
    let stream_chunk_id = stream_chunk_id.to_string();
    let session_id = session_id.to_string();
    let speaker = speaker.to_string();
    let text = text.to_string();
    tokio::task::spawn_blocking(move || {
        let db = Db::open_path(path).map_err(|e| e.to_string())?;
        db.transcript_chunk_upsert_stream_chunk(
            &stream_chunk_id,
            NewTranscriptChunk {
                session_id,
                speaker,
                text,
                start_sec,
                end_sec,
                is_partial,
            },
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

fn transcript_from_value(v: &Value) -> Option<(String, bool, f64, f64)> {
    let r: DgResults = serde_json::from_value(v.clone()).ok()?;
    if r.msg_type != "Results" {
        return None;
    }
    let ch = r.channel?;
    let alt = ch.alternatives.first()?;
    let text = alt.transcript.trim();
    if text.is_empty() {
        return None;
    }
    let start = r.start.unwrap_or(0.0);
    let end = start + r.duration.unwrap_or(0.0);
    let is_final = r.is_final.unwrap_or(false);
    Some((text.to_string(), is_final, start, end))
}

async fn handle_server_text(
    text: &str,
    session_id: &str,
    t: &tauri::ipc::Channel<TranscriptStreamEvent>,
    c: Option<&tauri::ipc::Channel<CostStreamEvent>>,
    active_chunk: &mut Option<String>,
    prompts_dir: &Path,
) -> Result<(), String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;

    if let Some(err) = v.get("err_msg").and_then(|x| x.as_str()) {
        let code = v.get("err_code").and_then(|x| x.as_str()).unwrap_or("?");
        return Err(format!("Deepgram error: {code} {err}"));
    }

    if v.get("type").and_then(|x| x.as_str()) == Some("Metadata") {
        return Ok(());
    }

    let Some((transcript, is_final, start_sec, end_sec)) = transcript_from_value(&v) else {
        return Ok(());
    };

    let speaker = "mixed";

    if !is_final {
        let id = active_chunk
            .get_or_insert_with(|| Uuid::new_v4().to_string())
            .clone();
        t.send(TranscriptStreamEvent::PartialChunk {
            session_id: session_id.into(),
            chunk_id: id.clone(),
            speaker: speaker.into(),
            text: transcript.clone(),
            start_sec,
            end_sec,
        })
        .map_err(|e| e.to_string())?;
        persist_chunk(
            &id,
            session_id,
            speaker,
            &transcript,
            start_sec,
            end_sec,
            true,
        )
        .await?;
    } else {
        let id = active_chunk
            .take()
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        t.send(TranscriptStreamEvent::FinalChunk {
            session_id: session_id.into(),
            chunk_id: id.clone(),
            speaker: speaker.into(),
            text: transcript.clone(),
            start_sec,
            end_sec,
        })
        .map_err(|e| e.to_string())?;
        persist_chunk(
            &id,
            session_id,
            speaker,
            &transcript,
            start_sec,
            end_sec,
            false,
        )
        .await?;

        if let Ok(db_path) = crate::db::default_database_path() {
            let sid = session_id.to_string();
            let cid = id.clone();
            let txt = transcript.clone();
            let tc = t.clone();
            let cc = c.cloned();
            let pd = prompts_dir.to_path_buf();
            let _ = tokio::task::spawn_blocking(move || match Db::open_path(db_path) {
                Ok(db) => {
                    let stage_c = crate::litellm::LitellmStageC { prompts_dir: pd };
                    if let Err(e) = crate::question_detector::on_final_chunk(
                        &db,
                        &tc,
                        cc.as_ref(),
                        &sid,
                        &cid,
                        &txt,
                        speaker,
                        &stage_c,
                    ) {
                        eprintln!("deepgram question detector: {e}");
                    }
                }
                Err(e) => eprintln!("deepgram question detector db: {e}"),
            })
            .await;
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn run_one_connection(
    api_key: &str,
    language: &str,
    session_id: &str,
    t: tauri::ipc::Channel<TranscriptStreamEvent>,
    c: Option<tauri::ipc::Channel<CostStreamEvent>>,
    s: tauri::ipc::Channel<StatusStreamEvent>,
    cancel: Arc<AtomicBool>,
    audio_rx: &mut tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
    prompts_dir: PathBuf,
) -> Result<(), String> {
    let req = build_listen_request(api_key, language)?;
    log_deepgram(format!(
        "websocket_handshake_start session_id={session_id} host={DEEPGRAM_HOST}"
    ));
    let (mut ws, _) = connect_async(req)
        .await
        .map_err(|e| format!("WebSocket: {e}"))?;
    log_deepgram(format!("websocket_handshake_ok session_id={session_id}"));

    send_status(&s, "listening", Some("deepgram connected"), Some("nova-3"))?;

    let mut active_chunk: Option<String> = None;
    let mut keepalive = interval(Duration::from_secs(KEEPALIVE_SECS));
    keepalive.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = keepalive.tick() => {
                if cancel.load(Ordering::SeqCst) {
                    break;
                }
                ws.send(Message::Text(r#"{"type":"KeepAlive"}"#.into())).await.map_err(|e| e.to_string())?;
            }
            pcm = audio_rx.recv() => {
                match pcm {
                    Some(bytes) if !bytes.is_empty() => {
                        ws.send(Message::Binary(bytes)).await.map_err(|e| e.to_string())?;
                    }
                    Some(_) => {}
                    None => break,
                }
            }
            msg = ws.next() => {
                match msg {
                    Some(Ok(Message::Text(txt))) => {
                        if let Err(e) =
                            handle_server_text(&txt, session_id, &t, c.as_ref(), &mut active_chunk, &prompts_dir).await
                        {
                            let phase = if e.starts_with("Deepgram error:") {
                                "invalid_credentials"
                            } else {
                                "stt_error"
                            };
                            let _ = send_status(&s, phase, Some(&e), Some("nova-3"));
                            return Err(e);
                        }
                    }
                    Some(Ok(Message::Binary(_))) => {}
                    Some(Ok(Message::Ping(p))) => {
                        ws.send(Message::Pong(p)).await.map_err(|e| e.to_string())?;
                    }
                    Some(Ok(Message::Pong(_))) | Some(Ok(Message::Frame(_))) => {}
                    Some(Ok(Message::Close(_))) => {
                        return Err("WebSocket closed by server".into());
                    }
                    Some(Err(e)) => return Err(format!("WebSocket: {e}")),
                    None => return Err("WebSocket stream ended".into()),
                }
            }
        }
    }

    let _ = ws
        .send(Message::Text(r#"{"type":"CloseStream"}"#.into()))
        .await;
    let _ = ws.close(None).await;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_deepgram_worker(
    api_key: String,
    language: String,
    session_id: String,
    wasapi_loopback: bool,
    prompts_dir: PathBuf,
    t: tauri::ipc::Channel<TranscriptStreamEvent>,
    c: Option<tauri::ipc::Channel<CostStreamEvent>>,
    s: tauri::ipc::Channel<StatusStreamEvent>,
    cancel: Arc<AtomicBool>,
    audio_rx: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
    running: Arc<Mutex<bool>>,
) {
    struct Guard {
        running: Arc<Mutex<bool>>,
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            if let Ok(mut g) = self.running.lock() {
                *g = false;
            }
        }
    }
    let _guard = Guard {
        running: running.clone(),
    };

    fn is_deepgram_non_retryable(err: &str) -> bool {
        err.starts_with("Deepgram error:") || err.contains("401") || err.contains("403")
    }

    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            log_deepgram(format!("worker runtime init failed: {e}"));
            let _ = send_idle(&s);
            return;
        }
    };

    log_deepgram(format!(
        "worker_begin session_id={session_id} language={language} wasapi_loopback={wasapi_loopback} max_connect_attempts={MAX_CONNECT_ATTEMPTS}"
    ));

    rt.block_on(async move {
        let mut audio_rx = audio_rx;
        let mut last_err: Option<String> = None;
        for attempt in 0..MAX_CONNECT_ATTEMPTS {
            if cancel.load(Ordering::SeqCst) {
                break;
            }
            log_deepgram(format!(
                "connect_attempt attempt={} max={MAX_CONNECT_ATTEMPTS} session_id={session_id}",
                attempt + 1
            ));
            if attempt > 0 {
                let _ = send_status(
                    &s,
                    "reconnecting",
                    Some(&format!("deepgram reconnect attempt {attempt}")),
                    Some("nova-3"),
                );
                let ms = BACKOFF_MS
                    .get((attempt - 1) as usize)
                    .copied()
                    .unwrap_or(4000);
                sleep(Duration::from_millis(ms)).await;
            }
            if cancel.load(Ordering::SeqCst) {
                break;
            }

            match run_one_connection(
                &api_key,
                &language,
                &session_id,
                t.clone(),
                c.clone(),
                s.clone(),
                cancel.clone(),
                &mut audio_rx,
                prompts_dir.clone(),
            )
            .await
            {
                Ok(()) => {
                    last_err = None;
                    break;
                }
                Err(e) => {
                    log_deepgram(format!("worker connection ended: {e}"));
                    last_err = Some(e.clone());
                    if is_deepgram_non_retryable(&e) {
                        break;
                    }
                }
            }
        }

        if let Some(e) = last_err {
            if !cancel.load(Ordering::SeqCst) {
                log_deepgram(format!("worker terminal error: {e}"));
                let _ = send_status(
                    &s,
                    "stt_error",
                    Some(&format!("Deepgram: {e}")),
                    Some("nova-3"),
                );
            }
        }

        log_deepgram("worker sending idle detail");
        let _ = send_idle(&s);
    });
}

fn load_deepgram_key() -> Result<String, String> {
    match credentials::load(CredentialSlot::DeepgramApiKey) {
        Ok(k) if !k.trim().is_empty() => Ok(k.trim().to_string()),
        Ok(_) => Err("Ключ Deepgram пустой. Сохраните ключ в настройках.".into()),
        Err(crate::credentials::CredentialError::Keyring(e)) => match e {
            keyring::Error::NoEntry => {
                Err("Ключ Deepgram не найден. Сохраните его в настройках.".into())
            }
            _ => Err(format!("{e}")),
        },
    }
}

/// Starts Deepgram streaming for `sessionId`. Requires registered transcript + status channels.
#[tauri::command(rename_all = "camelCase")]
pub fn deepgram_stt_start(
    app: AppHandle,
    hub: State<'_, SharedStreamHub>,
    db: State<'_, std::sync::Mutex<crate::db::Db>>,
    mock: State<'_, crate::mock_transcript::MockTranscriptState>,
    dg: State<'_, DeepgramSttState>,
    session_id: String,
    wasapi_loopback: Option<bool>,
) -> Result<(), String> {
    let prompts_dir = app.state::<PromptsRoot>().0.clone();
    let sid = session_id.trim().to_string();
    if sid.is_empty() {
        return Err("Укажите id сессии.".into());
    }

    let use_loopback = wasapi_loopback.unwrap_or(false);
    #[cfg(not(windows))]
    if use_loopback {
        return Err("WASAPI loopback доступен только на Windows.".into());
    }

    if mock.is_running()? {
        return Err("Сначала остановите mock STT.".into());
    }

    let running_now = {
        let g = dg
            .running
            .lock()
            .map_err(|_| "deepgram state lock poisoned".to_string())?;
        *g
    };
    if running_now {
        log_deepgram("start rejected: running flag already true");
        return Err("Deepgram STT уже запущен.".into());
    }

    let stale_handle = {
        let mut g = dg
            .inner
            .lock()
            .map_err(|_| "deepgram inner lock poisoned".to_string())?;
        if g.is_some() {
            log_deepgram("start: stale inner handle detected while running=false; cleaning up");
        }
        g.take()
    };
    if let Some(h) = stale_handle {
        if let Some(lj) = h.loopback_join {
            log_deepgram("start cleanup: joining stale WASAPI loopback thread");
            let _ = lj.join();
        }
        drop(h.audio_tx);
        log_deepgram("start cleanup: joining stale worker thread");
        let _ = h.join.join();
        log_deepgram("start cleanup: stale worker join finished");
    }

    let api_key = load_deepgram_key()?;
    let language = settings::load()
        .map(|s| s.primary_language)
        .unwrap_or_else(|_| "ru".into());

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
        DeepgramSnapshot {
            t: g.transcript.clone(),
            c: g.cost.clone(),
            s: g.status.clone(),
        }
    };

    let t = snapshot
        .t
        .ok_or_else(|| "Канал transcript не зарегистрирован.".to_string())?;
    let c = snapshot.c;
    let s = snapshot
        .s
        .ok_or_else(|| "Канал status не зарегистрирован.".to_string())?;

    dg.cancel.store(false, Ordering::SeqCst);
    dg.mark_running(true)?;
    log_deepgram(format!(
        "start accepted: session_id={session_id}, wasapi_loopback={}",
        use_loopback
    ));

    let (audio_tx, audio_rx) = tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();
    let cancel = dg.cancel.clone();
    let running = dg.running.clone();

    let loopback_join = {
        #[cfg(windows)]
        {
            if use_loopback {
                Some(crate::wasapi_loopback::spawn_loopback_thread(
                    audio_tx.clone(),
                    cancel.clone(),
                )?)
            } else {
                None
            }
        }
        #[cfg(not(windows))]
        {
            None
        }
    };

    let join = thread::spawn({
        let cancel_worker = cancel.clone();
        move || {
            run_deepgram_worker(
                api_key,
                language,
                sid,
                use_loopback,
                prompts_dir,
                t,
                c,
                s,
                cancel_worker,
                audio_rx,
                running,
            );
        }
    });

    {
        let mut g = dg
            .inner
            .lock()
            .map_err(|_| "deepgram inner lock poisoned".to_string())?;
        *g = Some(DeepgramRunHandle {
            audio_tx,
            join,
            loopback_join,
        });
    }
    log_deepgram("start completed: inner handle stored");

    Ok(())
}

/// Stops Deepgram worker (cooperative); closes audio sender so the async loop can exit.
#[tauri::command(rename_all = "camelCase")]
pub fn deepgram_stt_stop(dg: State<'_, DeepgramSttState>) -> Result<(), String> {
    log_deepgram("stop requested");
    dg.request_stop();
    let mut g = dg
        .inner
        .lock()
        .map_err(|_| "deepgram inner lock poisoned".to_string())?;
    if let Some(h) = g.take() {
        log_deepgram("stop: inner handle taken");
        if let Some(lj) = h.loopback_join {
            log_deepgram("stop: joining WASAPI loopback thread");
            let _ = lj.join();
        }
        log_deepgram("stop: dropping audio sender");
        drop(h.audio_tx);
        log_deepgram("stop: joining worker thread");
        let _ = h.join.join();
        log_deepgram("stop: worker join finished");
    } else {
        log_deepgram("stop: no inner handle present");
    }
    dg.mark_running(false)?;
    dg.cancel.store(false, Ordering::SeqCst);
    log_deepgram("stop completed: running=false cancel=false");
    Ok(())
}

/// Push one PCM16 little-endian mono frame (e.g. 16 kHz). Chunked invokes are OK.
#[tauri::command(rename_all = "camelCase")]
pub fn deepgram_stt_push_pcm(dg: State<'_, DeepgramSttState>, pcm: Vec<u8>) -> Result<(), String> {
    if pcm.is_empty() {
        return Ok(());
    }
    let g = dg
        .inner
        .lock()
        .map_err(|_| "deepgram inner lock poisoned".to_string())?;
    let Some(h) = g.as_ref() else {
        log_deepgram("push_pcm rejected: deepgram not running");
        return Err("Deepgram STT не запущен.".into());
    };
    h.audio_tx
        .send(pcm)
        .map_err(|_| "Не удалось отправить аудио (поток остановлен?).".to_string())
}

struct DeepgramSnapshot {
    t: Option<tauri::ipc::Channel<TranscriptStreamEvent>>,
    c: Option<tauri::ipc::Channel<CostStreamEvent>>,
    s: Option<tauri::ipc::Channel<StatusStreamEvent>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_results_interim() {
        let v = json!({
            "type": "Results",
            "channel_index": [0],
            "duration": 0.5,
            "start": 1.0,
            "is_final": false,
            "channel": {
                "alternatives": [{ "transcript": "hello", "confidence": 0.9, "words": [] }]
            },
            "metadata": {
                "request_id": "r1",
                "model_info": { "name": "nova-3", "version": "1", "arch": "x" },
                "model_uuid": "u"
            }
        });
        let r = transcript_from_value(&v).expect("some");
        assert_eq!(r.0, "hello");
        assert!(!r.1);
        assert!((r.2 - 1.0).abs() < f64::EPSILON);
    }
}
