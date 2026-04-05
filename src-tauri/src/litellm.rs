//! LiteLLM OpenAI-compatible HTTP client (`/v1/chat/completions`) + routing from settings and OS keyring.

use std::thread;
use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::context_builder;
use crate::credentials::{self, CredentialSlot};
use crate::db::Db;
use crate::llm_reliability;
use crate::question_detector::{StageCCallMeta, StageCClassifier, StageCOutcome};
use crate::settings::AppSettings;

/// UI / SQLite provider label (gateway), not the upstream vendor name.
pub const PROVIDER_LITELLM: &str = "litellm";

pub const DEFAULT_HINT_MODEL: &str = "claude-haiku-4-5-20251001";
pub const DEFAULT_CLASSIFIER_MODEL: &str = "claude-haiku-4-5-20251001";
pub const DEFAULT_DEEP_THINK_MODEL: &str = "claude-sonnet-4-6-20250514";

const MAX_COMPLETION_ATTEMPTS: usize = 3;
const BACKOFF_MS: [u64; 2] = [1000, 2000];
const CONNECT_TIMEOUT_SECS: u64 = 15;
const REQUEST_TIMEOUT_SECS: u64 = 90;
const RATE_LIMIT_FALLBACK_MS: u64 = 2000;
const RATE_LIMIT_RETRY_AFTER_CAP_SECS: u64 = 60;

#[derive(Debug, Clone)]
pub struct LlmRoutingSnapshot {
    pub base_url: String,
    pub api_key: Option<String>,
    pub hint_model: String,
    pub classifier_model: String,
    pub deep_think_model: String,
}

impl LlmRoutingSnapshot {
    pub fn from_settings(settings: &AppSettings) -> Self {
        let hint = if settings.default_hint_model.trim().is_empty() {
            DEFAULT_HINT_MODEL.to_string()
        } else {
            settings.default_hint_model.trim().to_string()
        };
        let classifier = if settings.default_classifier_model.trim().is_empty() {
            DEFAULT_CLASSIFIER_MODEL.to_string()
        } else {
            settings.default_classifier_model.trim().to_string()
        };
        let deep = if settings.default_deep_think_model.trim().is_empty() {
            DEFAULT_DEEP_THINK_MODEL.to_string()
        } else {
            settings.default_deep_think_model.trim().to_string()
        };
        Self {
            base_url: settings.litellm_base_url.trim().to_string(),
            api_key: None,
            hint_model: hint,
            classifier_model: classifier,
            deep_think_model: deep,
        }
    }

    pub fn with_api_key(mut self, key: Option<String>) -> Self {
        self.api_key = key;
        self
    }
}

pub fn load_routing_snapshot() -> Result<LlmRoutingSnapshot, String> {
    let settings = crate::settings::load().map_err(|e| e.to_string())?;
    let key = match credentials::load(CredentialSlot::LitellmApiKey) {
        Ok(k) if !k.trim().is_empty() => Some(k.trim().to_string()),
        Ok(_) => None,
        Err(credentials::CredentialError::Keyring(e)) => match e {
            keyring::Error::NoEntry => None,
            _ => return Err(e.to_string()),
        },
    };
    Ok(LlmRoutingSnapshot::from_settings(&settings).with_api_key(key))
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum LlmHttpError {
    #[error("circuit open: too many recent failures; pause ~60s")]
    CircuitOpen,
    #[error("invalid credentials (HTTP {0})")]
    InvalidCredentials(u16),
    #[error("rate limited (HTTP {0})")]
    RateLimited(u16),
    #[error("timeout waiting for LiteLLM")]
    Timeout,
    #[error("no assistant content in completion")]
    EmptyContent,
    #[error("JSON: {0}")]
    Json(String),
    #[error("HTTP {status}")]
    HttpStatus { status: u16 },
    #[error("transport: {0}")]
    Transport(String),
}

impl LlmHttpError {
    fn is_retryable(&self) -> bool {
        match self {
            LlmHttpError::Timeout => true,
            LlmHttpError::RateLimited(_) => true,
            LlmHttpError::HttpStatus { status } => {
                *status == 408 || *status == 425 || *status == 429 || (500..=599).contains(status)
            }
            LlmHttpError::Transport(_) => true,
            LlmHttpError::CircuitOpen
            | LlmHttpError::InvalidCredentials(_)
            | LlmHttpError::EmptyContent
            | LlmHttpError::Json(_) => false,
        }
    }

    /// Short tag for Sentry `llm.failure_kind` (no bodies, no secrets).
    /// Pair with stable `LITELLM_*` codes in `llm_commands::hint_failure_code` → Sentry `llm.failure_code`.
    pub fn observability_kind(&self) -> &'static str {
        match self {
            LlmHttpError::CircuitOpen => "circuit_open",
            LlmHttpError::InvalidCredentials(_) => "invalid_credentials",
            LlmHttpError::RateLimited(_) => "rate_limited",
            LlmHttpError::Timeout => "timeout",
            LlmHttpError::EmptyContent => "empty_content",
            LlmHttpError::Json(_) => "json",
            LlmHttpError::HttpStatus { .. } => "http_status",
            LlmHttpError::Transport(_) => "transport",
        }
    }
}

fn classify_http_status(status: StatusCode) -> LlmHttpError {
    let code = status.as_u16();
    match code {
        401 | 403 => LlmHttpError::InvalidCredentials(code),
        429 => LlmHttpError::RateLimited(code),
        _ if status.is_server_error() || code == 408 || code == 425 => {
            LlmHttpError::HttpStatus { status: code }
        }
        _ => LlmHttpError::HttpStatus { status: code },
    }
}

fn parse_retry_after(headers: &reqwest::header::HeaderMap) -> Option<u64> {
    headers
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
}

fn rate_limit_sleep_hint(headers: Option<&reqwest::header::HeaderMap>) -> Duration {
    let secs = headers
        .and_then(parse_retry_after)
        .map(|s| s.min(RATE_LIMIT_RETRY_AFTER_CAP_SECS))
        .unwrap_or(0);
    if secs > 0 {
        Duration::from_secs(secs)
    } else {
        Duration::from_millis(RATE_LIMIT_FALLBACK_MS)
    }
}

#[derive(Debug, Clone)]
pub struct ChatCompletionResult {
    pub content: String,
    pub model_reported: String,
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub estimated_cost_usd: f64,
}

#[derive(Serialize)]
pub(crate) struct ChatMessage<'a> {
    pub(crate) role: &'a str,
    pub(crate) content: &'a str,
}

#[derive(Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
    model: Option<String>,
}

#[derive(Deserialize)]
struct Choice {
    message: Option<MessageBody>,
}

#[derive(Deserialize)]
struct MessageBody {
    content: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    prompt_tokens: Option<i32>,
    completion_tokens: Option<i32>,
}

fn build_http_client() -> Result<Client, LlmHttpError> {
    Client::builder()
        .connect_timeout(Duration::from_secs(CONNECT_TIMEOUT_SECS))
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(|e| LlmHttpError::Transport(e.to_string()))
}

#[allow(clippy::result_large_err)]
fn post_chat_completion_attempt(
    snapshot: &LlmRoutingSnapshot,
    model: &str,
    messages: &[ChatMessage<'_>],
    max_tokens: u32,
    temperature: f32,
) -> Result<ChatCompletionResult, (LlmHttpError, Option<HeaderMap>)> {
    let base = snapshot.base_url.trim_end_matches('/');
    let url = format!("{base}/v1/chat/completions");

    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    if let Some(ref k) = snapshot.api_key {
        let v = format!("Bearer {}", k.trim());
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&v).map_err(|e| {
                (
                    LlmHttpError::Transport(format!("authorization header: {e}")),
                    None,
                )
            })?,
        );
    }

    let body = json!({
        "model": model,
        "messages": messages,
        "max_tokens": max_tokens,
        "temperature": temperature,
        "stream": false,
    });

    let client = build_http_client().map_err(|e| (e, None))?;
    let resp = client
        .post(&url)
        .headers(headers)
        .json(&body)
        .send()
        .map_err(|e| {
            let err = if e.is_timeout() {
                LlmHttpError::Timeout
            } else {
                LlmHttpError::Transport(e.to_string())
            };
            (err, None)
        })?;

    let cost_hdr = resp
        .headers()
        .get("x-litellm-response-cost")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(0.0);

    let status = resp.status();
    let hdrs = resp.headers().clone();
    if !status.is_success() {
        let _ = resp.bytes();
        return Err((classify_http_status(status), Some(hdrs)));
    }

    let parsed: ChatCompletionResponse = resp
        .json()
        .map_err(|e| (LlmHttpError::Json(e.to_string()), None))?;

    let content = parsed
        .choices
        .first()
        .and_then(|c| c.message.as_ref())
        .and_then(|m| m.content.as_ref())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or((LlmHttpError::EmptyContent, None))?;

    let prompt_tokens = parsed
        .usage
        .as_ref()
        .and_then(|u| u.prompt_tokens)
        .unwrap_or(0);
    let completion_tokens = parsed
        .usage
        .as_ref()
        .and_then(|u| u.completion_tokens)
        .unwrap_or(0);

    let model_reported = parsed
        .model
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| model.to_string());

    Ok(ChatCompletionResult {
        content,
        model_reported,
        prompt_tokens,
        completion_tokens,
        estimated_cost_usd: if cost_hdr > 0.0 { cost_hdr } else { 0.0 },
    })
}

pub(crate) fn post_chat_completion(
    snapshot: &LlmRoutingSnapshot,
    model: &str,
    messages: &[ChatMessage<'_>],
    max_tokens: u32,
    temperature: f32,
) -> Result<ChatCompletionResult, LlmHttpError> {
    llm_reliability::llm_circuit_check().map_err(|_| LlmHttpError::CircuitOpen)?;

    let mut last: Option<LlmHttpError> = None;
    let mut last_rate_headers: Option<HeaderMap> = None;

    for attempt in 0..MAX_COMPLETION_ATTEMPTS {
        if attempt > 0 {
            let wait = match &last {
                Some(LlmHttpError::RateLimited(_)) => {
                    rate_limit_sleep_hint(last_rate_headers.as_ref())
                }
                _ => Duration::from_millis(BACKOFF_MS[attempt - 1]),
            };
            thread::sleep(wait);
        }

        match post_chat_completion_attempt(snapshot, model, messages, max_tokens, temperature) {
            Ok(r) => {
                llm_reliability::llm_circuit_on_success();
                return Ok(r);
            }
            Err((e, hdrs)) => {
                if matches!(e, LlmHttpError::RateLimited(_)) {
                    last_rate_headers = hdrs;
                } else {
                    last_rate_headers = None;
                }
                last = Some(e);
                let e_ref = last.as_ref().unwrap();
                if !e_ref.is_retryable() || attempt + 1 >= MAX_COMPLETION_ATTEMPTS {
                    llm_reliability::llm_circuit_on_failure();
                    return Err(e_ref.clone());
                }
            }
        }
    }

    Err(last.expect("retry loop always returns on last attempt"))
}

pub fn parse_classifier_reply(raw: &str) -> Option<StageCOutcome> {
    let upper = raw.trim().to_uppercase();
    let first = upper.split_whitespace().next()?;
    if first.starts_with("QUESTION") {
        return Some(StageCOutcome::Question(0.82));
    }
    if first.starts_with("NOT") {
        return Some(StageCOutcome::NotQuestion(0.78));
    }
    None
}

/// Stage C: Haiku (or configured model) via LiteLLM; `classifier.md` is the system prompt.
#[derive(Debug, Clone)]
pub struct LitellmStageC {
    pub prompts_dir: std::path::PathBuf,
}

impl StageCClassifier for LitellmStageC {
    fn classify(
        &self,
        session_id: &str,
        context: &[String],
        text: &str,
    ) -> Option<(StageCOutcome, StageCCallMeta)> {
        let snapshot = load_routing_snapshot().ok()?;
        let template = std::fs::read_to_string(self.prompts_dir.join("classifier.md")).ok()?;
        let user = if !session_id.is_empty() {
            if let Ok(db) = Db::open_default_path() {
                context_builder::build_classifier_user_content(&db, session_id, context, text)
            } else {
                fallback_classifier_user(context, text)
            }
        } else {
            fallback_classifier_user(context, text)
        };

        let messages = [
            ChatMessage {
                role: "system",
                content: template.trim(),
            },
            ChatMessage {
                role: "user",
                content: &user,
            },
        ];

        let res =
            post_chat_completion(&snapshot, &snapshot.classifier_model, &messages, 32, 0.0).ok()?;

        let outcome = parse_classifier_reply(&res.content)?;
        let meta = StageCCallMeta {
            provider: PROVIDER_LITELLM.to_string(),
            model: res.model_reported.clone(),
            prompt_tokens: res.prompt_tokens,
            completion_tokens: res.completion_tokens,
            estimated_cost_usd: res.estimated_cost_usd,
        };
        Some((outcome, meta))
    }
}

fn fallback_classifier_user(prior_final_lines: &[String], current_line: &str) -> String {
    let ctx_block = if prior_final_lines.is_empty() {
        "(none)".to_string()
    } else {
        prior_final_lines.join("\n---\n")
    };
    format!(
        "Context (previous final lines, oldest first):\n{ctx_block}\n\nCurrent line:\n{current_line}"
    )
}

fn find_bytes_ci(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    for i in 0..=hay.len() - needle.len() {
        let mut ok = true;
        for j in 0..needle.len() {
            if !hay[i + j].eq_ignore_ascii_case(&needle[j]) {
                ok = false;
                break;
            }
        }
        if ok {
            return Some(i);
        }
    }
    None
}

/// Split model output into answer / advice blocks (same sections as `docs/prompt-output-contract.md`).
pub fn split_hint_sections(raw: &str) -> (String, String) {
    let b = raw.as_bytes();
    let ans_idx = find_bytes_ci(b, b"[answer]");
    let adv_idx = find_bytes_ci(b, b"[advice]");

    match (ans_idx, adv_idx) {
        (Some(a), Some(d)) if d > a => {
            let answer = raw[a..d].trim().to_string();
            let advice = raw[d..].trim().to_string();
            (answer, advice)
        }
        (Some(a), _) => (raw[a..].trim().to_string(), String::new()),
        _ => {
            if let Some(d) = adv_idx {
                let before = raw[..d].trim().to_string();
                let advice = raw[d..].trim().to_string();
                (before, advice)
            } else {
                (raw.trim().to_string(), String::new())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_hint_sections_finds_advice() {
        let raw = "[TYPE] Behavioral\n\n[ANSWER]\n• a\n\n[ADVICE]\nGo slow.";
        let (a, adv) = split_hint_sections(raw);
        assert!(a.contains("[ANSWER]"));
        assert!(adv.contains("[ADVICE]"));
    }

    #[test]
    fn parse_classifier_basic() {
        assert!(matches!(
            parse_classifier_reply("QUESTION"),
            Some(StageCOutcome::Question(_))
        ));
        assert!(matches!(
            parse_classifier_reply("NOT"),
            Some(StageCOutcome::NotQuestion(_))
        ));
    }

    #[test]
    fn retryable_classification() {
        assert!(LlmHttpError::Timeout.is_retryable());
        assert!(LlmHttpError::RateLimited(429).is_retryable());
        assert!(LlmHttpError::HttpStatus { status: 503 }.is_retryable());
        assert!(!LlmHttpError::InvalidCredentials(401).is_retryable());
        assert!(!LlmHttpError::CircuitOpen.is_retryable());
    }
}
