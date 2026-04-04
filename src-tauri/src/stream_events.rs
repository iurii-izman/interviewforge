//! Typed payloads for high-frequency IPC streams (transcript, hint, cost, status).
//! Not persisted here — separate from SQLite CRUD (`ipc_data` / `data_commands`).

use serde::{Deserialize, Serialize};

/// Transcript stream: partial/final text segments (STT pipeline will emit these later).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TranscriptStreamEvent {
    PartialChunk {
        session_id: String,
        chunk_id: String,
        speaker: String,
        text: String,
        start_sec: f64,
        end_sec: f64,
    },
    FinalChunk {
        session_id: String,
        chunk_id: String,
        speaker: String,
        text: String,
        start_sec: f64,
        end_sec: f64,
    },
    /// Finalized question marker (SQLite `detected_question` row created).
    QuestionDetected {
        session_id: String,
        chunk_id: String,
        detected_question_id: String,
        normalized_text: String,
        confidence: f64,
        detection_stage: String,
        question_type: String,
    },
    Cleared {
        session_id: String,
    },
}

/// Hint stream: incremental answer/advice text (LLM streaming will map here later).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum HintStreamEvent {
    /// Emitted before the LiteLLM request returns; same `hint_id` as DB `ai_response` row.
    HintRunStarted {
        session_id: String,
        hint_id: String,
        is_deep_think: bool,
    },
    /// LLM request failed after `HintRunStarted` (no user content in payload).
    HintFailed {
        session_id: String,
        hint_id: String,
        /// Stable code for UI: `LITELLM_INVALID_CREDENTIALS`, `LITELLM_RATE_LIMITED`, `LITELLM_TIMEOUT`,
        /// `LITELLM_CIRCUIT_OPEN`, `LITELLM_EMPTY_RESPONSE`, `LITELLM_BAD_RESPONSE`, `LITELLM_HTTP_ERROR`,
        /// `LITELLM_TRANSPORT`, or legacy `LITELLM_REQUEST_FAILED`. No error body.
        code: String,
    },
    AnswerDelta {
        session_id: String,
        hint_id: String,
        delta: String,
    },
    AdviceDelta {
        session_id: String,
        hint_id: String,
        delta: String,
    },
    SegmentComplete {
        session_id: String,
        hint_id: String,
        segment: String,
    },
    HintComplete {
        session_id: String,
        hint_id: String,
    },
}

/// Cost stream: running meter for the active session (aggregator / LiteLLM hooks later).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CostStreamEvent {
    SessionTotal {
        session_id: String,
        total_usd: f64,
        currency: String,
    },
    LineItem {
        session_id: String,
        amount_usd: f64,
        event_type: String,
        provider: String,
        model: String,
    },
}

/// UI / pipeline status (mandatory transparency: recording, provider, model, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum StatusStreamEvent {
    Phase {
        phase: String,
        detail: Option<String>,
        provider: Option<String>,
        model: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcript_event_json_has_kind_tag() {
        let e = TranscriptStreamEvent::PartialChunk {
            session_id: "s1".into(),
            chunk_id: "c1".into(),
            speaker: "interviewer".into(),
            text: "Hello".into(),
            start_sec: 0.0,
            end_sec: 0.4,
        };
        let v = serde_json::to_value(&e).expect("json");
        assert_eq!(v.get("kind").and_then(|x| x.as_str()), Some("partialChunk"));
        assert!(v.get("sessionId").is_some());
    }

    #[test]
    fn question_detected_event_json_kind() {
        let e = TranscriptStreamEvent::QuestionDetected {
            session_id: "s1".into(),
            chunk_id: "c1".into(),
            detected_question_id: "q1".into(),
            normalized_text: "Hello?".into(),
            confidence: 0.9,
            detection_stage: "A".into(),
            question_type: "unknown".into(),
        };
        let v = serde_json::to_value(&e).expect("json");
        assert_eq!(
            v.get("kind").and_then(|x| x.as_str()),
            Some("questionDetected")
        );
    }

    #[test]
    fn hint_run_started_json_kind() {
        let e = HintStreamEvent::HintRunStarted {
            session_id: "s1".into(),
            hint_id: "h1".into(),
            is_deep_think: false,
        };
        let v = serde_json::to_value(&e).expect("json");
        assert_eq!(
            v.get("kind").and_then(|x| x.as_str()),
            Some("hintRunStarted")
        );
        assert!(v.get("isDeepThink").is_some());
    }
}
