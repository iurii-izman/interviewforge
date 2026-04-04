//! Optional observability hooks. Langfuse/Sentry stay off the critical path (see docs).

use std::borrow::Cow;
use std::time::Duration;

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use chrono::Utc;
use reqwest::blocking::Client;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde_json::json;
use uuid::Uuid;

/// Metadata for one completed LLM call (SQLite persistence + future Langfuse spans).
#[derive(Debug, Clone)]
#[allow(dead_code)] // Fields consumed when Langfuse HTTP is wired; kept stable for M11+.
pub struct LlmObservation {
    pub path_type: &'static str,
    pub session_id: String,
    pub detected_question_id: Option<String>,
    pub provider: String,
    pub model: String,
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub estimated_cost_usd: f64,
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn runtime_environment() -> String {
    if cfg!(debug_assertions) {
        "development".to_string()
    } else {
        "production".to_string()
    }
}

pub fn init_runtime() {
    if let Some(dsn) = non_empty_env("SENTRY_DSN") {
        let guard = sentry::init((
            dsn,
            sentry::ClientOptions {
                release: option_env!("CARGO_PKG_VERSION").map(|v| Cow::Owned(v.to_string())),
                environment: Some(Cow::Owned(runtime_environment())),
                ..Default::default()
            },
        ));
        std::mem::forget(guard);
    }
}

fn emit_langfuse_async(obs: LlmObservation) {
    let Some(public_key) = non_empty_env("LANGFUSE_PUBLIC_KEY") else {
        return;
    };
    let Some(secret_key) = non_empty_env("LANGFUSE_SECRET_KEY") else {
        return;
    };
    let Some(base_url) = non_empty_env("LANGFUSE_BASE_URL") else {
        return;
    };

    std::thread::spawn(move || {
        let now = Utc::now().to_rfc3339();
        let trace_id = Uuid::new_v4().to_string();
        let generation_id = Uuid::new_v4().to_string();
        let auth = format!(
            "Basic {}",
            BASE64_STANDARD.encode(format!("{public_key}:{secret_key}"))
        );
        let endpoint = format!("{}/api/public/ingestion", base_url.trim_end_matches('/'));
        let total_tokens = obs.prompt_tokens.saturating_add(obs.completion_tokens);

        let payload = json!({
            "batch": [
                {
                    "id": Uuid::new_v4().to_string(),
                    "timestamp": now,
                    "type": "trace-create",
                    "body": {
                        "id": trace_id,
                        "timestamp": now,
                        "name": obs.path_type,
                        "sessionId": obs.session_id,
                        "environment": runtime_environment(),
                        "metadata": {
                            "provider": obs.provider,
                            "model": obs.model,
                            "pathType": obs.path_type,
                            "detectedQuestionId": obs.detected_question_id,
                        }
                    }
                },
                {
                    "id": Uuid::new_v4().to_string(),
                    "timestamp": now,
                    "type": "generation-create",
                    "body": {
                        "id": generation_id,
                        "traceId": trace_id,
                        "name": obs.path_type,
                        "startTime": now,
                        "completionStartTime": now,
                        "endTime": now,
                        "model": obs.model,
                        "environment": runtime_environment(),
                        "usage": {
                            "promptTokens": obs.prompt_tokens,
                            "completionTokens": obs.completion_tokens,
                            "totalTokens": total_tokens
                        },
                        "costDetails": {
                            "total": obs.estimated_cost_usd
                        },
                        "metadata": {
                            "provider": obs.provider,
                            "pathType": obs.path_type,
                            "detectedQuestionId": obs.detected_question_id,
                        }
                    }
                }
            ]
        });

        let client = match Client::builder().timeout(Duration::from_secs(3)).build() {
            Ok(c) => c,
            Err(_) => return,
        };

        let send_result = client
            .post(endpoint)
            .header(CONTENT_TYPE, "application/json")
            .header(AUTHORIZATION, auth)
            .json(&payload)
            .send();

        if let Err(err) = send_result {
            sentry::capture_message(
                &format!("Langfuse ingestion failed: {err}"),
                sentry::Level::Warning,
            );
        }
    });
}

/// Called after tokens/cost are known and rows are written. No secrets; no required network I/O in M10.
///
/// When Langfuse is enabled (env vars set outside the repo), this is the single extension point to attach
/// traces without refactoring the LiteLLM client.
pub fn on_llm_completed(obs: &LlmObservation) {
    emit_langfuse_async(obs.clone());
}

/// LiteLLM call failed after retries / circuit; tags only (no bodies, no keys).
pub fn on_llm_transport_failure(failure_kind: &str, path_type: Option<&str>) {
    if failure_kind.is_empty() {
        return;
    }
    sentry::configure_scope(|scope| {
        scope.set_tag("llm.failure_kind", failure_kind);
        if let Some(p) = path_type {
            scope.set_tag("llm.path_type", p);
        }
    });
    let suffix = path_type.map(|p| format!(" ({p})")).unwrap_or_default();
    sentry::capture_message(
        &format!("LiteLLM call failed{suffix}: {failure_kind}"),
        sentry::Level::Warning,
    );
}
