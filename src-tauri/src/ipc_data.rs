//! JSON DTOs for IPC (`camelCase` on the wire). Mirrors `db::models` without persistence details.

use serde::{Deserialize, Serialize};

use crate::db::{
    self, AiResponse, Cheatsheet, CostEvent, DomainProfile, NewCheatsheet, NewDomainProfile,
    NewProfile, NewSession, NewStoryCard, Profile, Session, SessionStatus, StoryCard,
    TranscriptChunk,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDto {
    pub id: String,
    pub name: String,
    pub resume_summary: String,
    pub target_role: String,
    pub target_company: String,
    pub primary_language: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Profile> for ProfileDto {
    fn from(p: Profile) -> Self {
        Self {
            id: p.id,
            name: p.name,
            resume_summary: p.resume_summary,
            target_role: p.target_role,
            target_company: p.target_company,
            primary_language: p.primary_language,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProfileDto {
    pub name: String,
    pub resume_summary: String,
    pub target_role: String,
    pub target_company: String,
    pub primary_language: String,
}

impl TryFrom<NewProfileDto> for NewProfile {
    type Error = ValidationError;

    fn try_from(d: NewProfileDto) -> Result<Self, Self::Error> {
        if d.name.trim().is_empty() {
            return Err(ValidationError::EmptyProfileName);
        }
        validate_language(d.primary_language.trim())?;
        Ok(Self {
            name: d.name.trim().to_string(),
            resume_summary: d.resume_summary.trim().to_string(),
            target_role: d.target_role.trim().to_string(),
            target_company: d.target_company.trim().to_string(),
            primary_language: d.primary_language.trim().to_string(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryCardDto {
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

impl From<StoryCard> for StoryCardDto {
    fn from(c: StoryCard) -> Self {
        Self {
            id: c.id,
            profile_id: c.profile_id,
            title: c.title,
            situation: c.situation,
            task: c.task,
            action: c.action,
            result: c.result,
            tags: c.tags,
            importance: c.importance,
            updated_at: c.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewStoryCardDto {
    pub profile_id: String,
    pub title: String,
    pub situation: String,
    pub task: String,
    pub action: String,
    pub result: String,
    pub tags: String,
    pub importance: i32,
}

impl From<NewStoryCardDto> for NewStoryCard {
    fn from(d: NewStoryCardDto) -> Self {
        Self {
            profile_id: d.profile_id.trim().to_string(),
            title: d.title.trim().to_string(),
            situation: d.situation.trim().to_string(),
            task: d.task.trim().to_string(),
            action: d.action.trim().to_string(),
            result: d.result.trim().to_string(),
            tags: d.tags.trim().to_string(),
            importance: d.importance,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheatsheetDto {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub markdown_path: String,
    pub updated_at: String,
}

impl From<Cheatsheet> for CheatsheetDto {
    fn from(c: Cheatsheet) -> Self {
        Self {
            id: c.id,
            profile_id: c.profile_id,
            title: c.title,
            markdown_path: c.markdown_path,
            updated_at: c.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewCheatsheetDto {
    pub profile_id: String,
    pub title: String,
    pub markdown_path: String,
}

impl From<NewCheatsheetDto> for NewCheatsheet {
    fn from(d: NewCheatsheetDto) -> Self {
        Self {
            profile_id: d.profile_id.trim().to_string(),
            title: d.title.trim().to_string(),
            markdown_path: d.markdown_path.trim().to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainProfileDto {
    pub id: String,
    pub name: String,
    pub prompt_path: String,
    pub description: String,
    pub is_builtin: bool,
}

impl From<DomainProfile> for DomainProfileDto {
    fn from(d: DomainProfile) -> Self {
        Self {
            id: d.id,
            name: d.name,
            prompt_path: d.prompt_path,
            description: d.description,
            is_builtin: d.is_builtin,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewDomainProfileDto {
    pub name: String,
    pub prompt_path: String,
    pub description: String,
}

impl From<NewDomainProfileDto> for NewDomainProfile {
    fn from(d: NewDomainProfileDto) -> Self {
        Self {
            name: d.name.trim().to_string(),
            prompt_path: d.prompt_path.trim().to_string(),
            description: d.description.trim().to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionDto {
    pub id: String,
    pub profile_id: String,
    pub domain_profile_id: String,
    pub status: String,
    pub retention_mode: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub notes: String,
    pub tags: String,
}

impl From<Session> for SessionDto {
    fn from(s: Session) -> Self {
        Self {
            id: s.id,
            profile_id: s.profile_id,
            domain_profile_id: s.domain_profile_id,
            status: s.status.as_str().to_string(),
            retention_mode: s.retention_mode,
            started_at: s.started_at,
            ended_at: s.ended_at,
            notes: s.notes,
            tags: s.tags,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSessionDraftDto {
    pub profile_id: String,
    pub domain_profile_id: String,
    /// When omitted, `default` preset is used.
    #[serde(default)]
    pub retention_mode: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationError {
    InvalidLanguage,
    EmptyProfileName,
    InvalidRetentionMode,
}

pub fn validate_language(s: &str) -> Result<(), ValidationError> {
    match s {
        "ru" | "en" => Ok(()),
        _ => Err(ValidationError::InvalidLanguage),
    }
}

/// Server-side merge for profile updates: keep `created_at`, refresh `updated_at`.
pub fn profile_from_update_dto(
    dto: ProfileDto,
    existing: Profile,
) -> Result<Profile, ValidationError> {
    if dto.name.trim().is_empty() {
        return Err(ValidationError::EmptyProfileName);
    }
    validate_language(dto.primary_language.trim())?;
    Ok(Profile {
        id: dto.id,
        name: dto.name.trim().to_string(),
        resume_summary: dto.resume_summary.trim().to_string(),
        target_role: dto.target_role.trim().to_string(),
        target_company: dto.target_company.trim().to_string(),
        primary_language: dto.primary_language.trim().to_string(),
        created_at: existing.created_at,
        updated_at: db::now_rfc3339(),
    })
}

pub fn story_card_from_update_dto(dto: StoryCardDto, existing: StoryCard) -> StoryCard {
    StoryCard {
        id: dto.id,
        profile_id: existing.profile_id,
        title: dto.title.trim().to_string(),
        situation: dto.situation.trim().to_string(),
        task: dto.task.trim().to_string(),
        action: dto.action.trim().to_string(),
        result: dto.result.trim().to_string(),
        tags: dto.tags.trim().to_string(),
        importance: dto.importance,
        updated_at: db::now_rfc3339(),
    }
}

pub fn cheatsheet_from_update_dto(dto: CheatsheetDto, existing: Cheatsheet) -> Cheatsheet {
    Cheatsheet {
        id: dto.id,
        profile_id: existing.profile_id,
        title: dto.title.trim().to_string(),
        markdown_path: dto.markdown_path.trim().to_string(),
        updated_at: db::now_rfc3339(),
    }
}

pub fn new_session_draft(
    profile_id: String,
    domain_profile_id: String,
    retention_mode: String,
) -> NewSession {
    NewSession {
        profile_id: profile_id.trim().to_string(),
        domain_profile_id: domain_profile_id.trim().to_string(),
        status: SessionStatus::Draft,
        retention_mode,
        started_at: db::now_rfc3339(),
        notes: String::new(),
        tags: String::new(),
    }
}

// --- Review / export (Milestone 14) ---

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptChunkReviewDto {
    pub id: String,
    pub speaker: String,
    pub text: String,
    pub start_sec: f64,
    pub end_sec: f64,
    pub is_partial: bool,
    pub created_at: String,
}

impl From<TranscriptChunk> for TranscriptChunkReviewDto {
    fn from(c: TranscriptChunk) -> Self {
        Self {
            id: c.id,
            speaker: c.speaker,
            text: c.text,
            start_sec: c.start_sec,
            end_sec: c.end_sec,
            is_partial: c.is_partial,
            created_at: c.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiResponseReviewDto {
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

impl From<AiResponse> for AiResponseReviewDto {
    fn from(a: AiResponse) -> Self {
        Self {
            id: a.id,
            detected_question_id: a.detected_question_id,
            provider: a.provider,
            model: a.model,
            answer_text: a.answer_text,
            advice_text: a.advice_text,
            is_deep_think: a.is_deep_think,
            prompt_tokens: a.prompt_tokens,
            completion_tokens: a.completion_tokens,
            estimated_cost_usd: a.estimated_cost_usd,
            created_at: a.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedQuestionReviewDto {
    pub id: String,
    pub transcript_chunk_id: String,
    pub normalized_text: String,
    pub question_type: String,
    pub confidence: f64,
    pub detection_stage: String,
    pub created_at: String,
    pub responses: Vec<AiResponseReviewDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CostEventReviewDto {
    pub id: String,
    pub provider: String,
    pub model: String,
    pub event_type: String,
    pub amount_usd: f64,
    pub created_at: String,
}

impl From<CostEvent> for CostEventReviewDto {
    fn from(c: CostEvent) -> Self {
        Self {
            id: c.id,
            provider: c.provider,
            model: c.model,
            event_type: c.event_type,
            amount_usd: c.amount_usd,
            created_at: c.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewNamedCountDto {
    pub key: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewCostByEventTypeDto {
    pub event_type: String,
    pub total_usd: f64,
    pub event_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSessionTimelineDto {
    pub first_transcript_chunk_at: Option<String>,
    pub last_transcript_chunk_at: Option<String>,
    pub first_detected_question_at: Option<String>,
    pub last_detected_question_at: Option<String>,
    pub first_cost_event_at: Option<String>,
    pub last_cost_event_at: Option<String>,
}

/// Descriptive aggregates from persisted session rows only (R02); not scoring.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSessionAnalyticsDto {
    pub transcript_chunk_count: usize,
    pub transcript_final_chunk_count: usize,
    pub transcript_partial_chunk_count: usize,
    pub transcript_total_chars: usize,
    pub transcript_timeline_span_sec: Option<f64>,
    pub transcript_distinct_speakers: usize,
    pub detected_question_count: usize,
    pub questions_with_any_saved_response: usize,
    pub questions_with_fast_hint_response: usize,
    pub questions_with_deep_think_response: usize,
    pub questions_without_saved_response: usize,
    pub ai_response_total_count: usize,
    pub ai_response_fast_count: usize,
    pub ai_response_deep_think_count: usize,
    pub hint_coverage_ratio: Option<f64>,
    pub question_type_counts: Vec<ReviewNamedCountDto>,
    pub detection_stage_counts: Vec<ReviewNamedCountDto>,
    pub cost_by_event_type: Vec<ReviewCostByEventTypeDto>,
    pub detection_confidence_average: Option<f64>,
    pub timeline: ReviewSessionTimelineDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewBundleDto {
    pub session: SessionDto,
    pub profile_name: String,
    pub domain_name: String,
    pub transcript: Vec<TranscriptChunkReviewDto>,
    pub questions: Vec<DetectedQuestionReviewDto>,
    pub cost_events: Vec<CostEventReviewDto>,
    pub cost_total_usd: f64,
    pub analytics: ReviewSessionAnalyticsDto,
}
