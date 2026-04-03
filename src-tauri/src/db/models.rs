use std::fmt;

/// Stored as TEXT in `session.status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    Draft,
    Live,
    Paused,
    Ended,
}

impl SessionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Live => "live",
            Self::Paused => "paused",
            Self::Ended => "ended",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "draft" => Some(Self::Draft),
            "live" => Some(Self::Live),
            "paused" => Some(Self::Paused),
            "ended" => Some(Self::Ended),
            _ => None,
        }
    }
}

impl fmt::Display for SessionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub resume_summary: String,
    pub target_role: String,
    pub target_company: String,
    pub primary_language: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewProfile {
    pub name: String,
    pub resume_summary: String,
    pub target_role: String,
    pub target_company: String,
    pub primary_language: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoryCard {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub situation: String,
    pub task: String,
    pub action: String,
    pub result: String,
    pub tags: String,
    pub importance: i32,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewStoryCard {
    pub profile_id: String,
    pub title: String,
    pub situation: String,
    pub task: String,
    pub action: String,
    pub result: String,
    pub tags: String,
    pub importance: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cheatsheet {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub markdown_path: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewCheatsheet {
    pub profile_id: String,
    pub title: String,
    pub markdown_path: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DomainProfile {
    pub id: String,
    pub name: String,
    pub prompt_path: String,
    pub description: String,
    pub is_builtin: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewDomainProfile {
    pub name: String,
    pub prompt_path: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub id: String,
    pub profile_id: String,
    pub domain_profile_id: String,
    pub status: SessionStatus,
    pub retention_mode: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub notes: String,
    pub tags: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewSession {
    pub profile_id: String,
    pub domain_profile_id: String,
    pub status: SessionStatus,
    pub retention_mode: String,
    pub started_at: String,
    pub notes: String,
    pub tags: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TranscriptChunk {
    pub id: String,
    pub session_id: String,
    pub speaker: String,
    pub text: String,
    pub start_sec: f64,
    pub end_sec: f64,
    pub is_partial: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewTranscriptChunk {
    pub session_id: String,
    pub speaker: String,
    pub text: String,
    pub start_sec: f64,
    pub end_sec: f64,
    pub is_partial: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DetectedQuestion {
    pub id: String,
    pub session_id: String,
    pub transcript_chunk_id: String,
    pub normalized_text: String,
    pub question_type: String,
    pub confidence: f64,
    pub detection_stage: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewDetectedQuestion {
    pub session_id: String,
    pub transcript_chunk_id: String,
    pub normalized_text: String,
    pub question_type: String,
    pub confidence: f64,
    pub detection_stage: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AiResponse {
    pub id: String,
    pub detected_question_id: String,
    pub provider: String,
    pub model: String,
    pub answer_text: String,
    pub advice_text: String,
    pub is_deep_think: bool,
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub estimated_cost_usd: f64,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewAiResponse {
    pub detected_question_id: String,
    pub provider: String,
    pub model: String,
    pub answer_text: String,
    pub advice_text: String,
    pub is_deep_think: bool,
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub estimated_cost_usd: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CostEvent {
    pub id: String,
    pub session_id: String,
    pub provider: String,
    pub model: String,
    pub event_type: String,
    pub amount_usd: f64,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewCostEvent {
    pub session_id: String,
    pub provider: String,
    pub model: String,
    pub event_type: String,
    pub amount_usd: f64,
}
