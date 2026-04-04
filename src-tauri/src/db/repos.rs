use rusqlite::{params, OptionalExtension, Row};

use uuid::Uuid;

use super::models::*;
use super::{now_rfc3339, Db, DbError};

impl Db {
    // --- Profile ---

    pub fn profile_insert(&self, new: NewProfile) -> Result<String, DbError> {
        let id = Uuid::new_v4().to_string();
        let now = now_rfc3339();
        self.conn().execute(
            "INSERT INTO profile (id, name, resume_summary, target_role, target_company, primary_language, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id,
                new.name,
                new.resume_summary,
                new.target_role,
                new.target_company,
                new.primary_language,
                now,
                now,
            ],
        )?;
        Ok(id)
    }

    pub fn profile_get(&self, id: &str) -> Result<Option<Profile>, DbError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, name, resume_summary, target_role, target_company, primary_language, created_at, updated_at
                 FROM profile WHERE id = ?1",
            )?;
        let row = stmt
            .query_row(params![id], map_profile_row)
            .optional()
            .map_err(DbError::from)?;
        Ok(row)
    }

    pub fn profile_list(&self) -> Result<Vec<Profile>, DbError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, name, resume_summary, target_role, target_company, primary_language, created_at, updated_at
                 FROM profile ORDER BY updated_at DESC",
            )?;
        let rows = stmt.query_map([], map_profile_row)?;
        collect_rows(rows)
    }

    pub fn profile_update(&self, profile: &Profile) -> Result<bool, DbError> {
        let n = self.conn().execute(
            "UPDATE profile SET name = ?2, resume_summary = ?3, target_role = ?4, target_company = ?5,
             primary_language = ?6, updated_at = ?7 WHERE id = ?1",
            params![
                profile.id,
                profile.name,
                profile.resume_summary,
                profile.target_role,
                profile.target_company,
                profile.primary_language,
                profile.updated_at,
            ],
        )?;
        Ok(n > 0)
    }

    pub fn profile_delete(&self, id: &str) -> Result<bool, DbError> {
        let n = self
            .conn()
            .execute("DELETE FROM profile WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    // --- Story card ---

    pub fn story_card_insert(&self, new: NewStoryCard) -> Result<String, DbError> {
        let id = Uuid::new_v4().to_string();
        let now = now_rfc3339();
        self.conn().execute(
            "INSERT INTO story_card (id, profile_id, title, situation, task, action, result, tags, importance, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                id,
                new.profile_id,
                new.title,
                new.situation,
                new.task,
                new.action,
                new.result,
                new.tags,
                new.importance,
                now,
            ],
        )?;
        Ok(id)
    }

    pub fn story_card_get(&self, id: &str) -> Result<Option<StoryCard>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, profile_id, title, situation, task, action, result, tags, importance, updated_at
             FROM story_card WHERE id = ?1",
        )?;
        let row = stmt
            .query_row(params![id], map_story_card_row)
            .optional()
            .map_err(DbError::from)?;
        Ok(row)
    }

    pub fn story_cards_list_for_profile(
        &self,
        profile_id: &str,
    ) -> Result<Vec<StoryCard>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, profile_id, title, situation, task, action, result, tags, importance, updated_at
             FROM story_card WHERE profile_id = ?1 ORDER BY importance DESC, updated_at DESC",
        )?;
        let rows = stmt.query_map(params![profile_id], map_story_card_row)?;
        collect_rows(rows)
    }

    pub fn story_card_update(&self, card: &StoryCard) -> Result<bool, DbError> {
        let n = self.conn().execute(
            "UPDATE story_card SET title = ?2, situation = ?3, task = ?4, action = ?5, result = ?6, tags = ?7, importance = ?8, updated_at = ?9
             WHERE id = ?1",
            params![
                card.id,
                card.title,
                card.situation,
                card.task,
                card.action,
                card.result,
                card.tags,
                card.importance,
                card.updated_at,
            ],
        )?;
        Ok(n > 0)
    }

    pub fn story_card_delete(&self, id: &str) -> Result<bool, DbError> {
        let n = self
            .conn()
            .execute("DELETE FROM story_card WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    // --- Cheatsheet ---

    pub fn cheatsheet_insert(&self, new: NewCheatsheet) -> Result<String, DbError> {
        let id = Uuid::new_v4().to_string();
        let now = now_rfc3339();
        self.conn().execute(
            "INSERT INTO cheatsheet (id, profile_id, title, markdown_path, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, new.profile_id, new.title, new.markdown_path, now],
        )?;
        Ok(id)
    }

    pub fn cheatsheet_get(&self, id: &str) -> Result<Option<Cheatsheet>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, profile_id, title, markdown_path, updated_at FROM cheatsheet WHERE id = ?1",
        )?;
        let row = stmt
            .query_row(params![id], map_cheatsheet_row)
            .optional()
            .map_err(DbError::from)?;
        Ok(row)
    }

    pub fn cheatsheets_list_for_profile(
        &self,
        profile_id: &str,
    ) -> Result<Vec<Cheatsheet>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, profile_id, title, markdown_path, updated_at FROM cheatsheet WHERE profile_id = ?1 ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map(params![profile_id], map_cheatsheet_row)?;
        collect_rows(rows)
    }

    pub fn cheatsheet_update(&self, sheet: &Cheatsheet) -> Result<bool, DbError> {
        let n = self.conn().execute(
            "UPDATE cheatsheet SET title = ?2, markdown_path = ?3, updated_at = ?4 WHERE id = ?1",
            params![sheet.id, sheet.title, sheet.markdown_path, sheet.updated_at],
        )?;
        Ok(n > 0)
    }

    pub fn cheatsheet_delete(&self, id: &str) -> Result<bool, DbError> {
        let n = self
            .conn()
            .execute("DELETE FROM cheatsheet WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    // --- Domain profile ---

    pub fn domain_profile_list(&self) -> Result<Vec<DomainProfile>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, name, prompt_path, description, is_builtin FROM domain_profile ORDER BY is_builtin DESC, name ASC",
        )?;
        let rows = stmt.query_map([], map_domain_profile_row)?;
        collect_rows(rows)
    }

    pub fn domain_profile_get(&self, id: &str) -> Result<Option<DomainProfile>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, name, prompt_path, description, is_builtin FROM domain_profile WHERE id = ?1",
        )?;
        let row = stmt
            .query_row(params![id], map_domain_profile_row)
            .optional()
            .map_err(DbError::from)?;
        Ok(row)
    }

    pub fn domain_profile_insert_custom(&self, new: NewDomainProfile) -> Result<String, DbError> {
        let id = Uuid::new_v4().to_string();
        self.conn().execute(
            "INSERT INTO domain_profile (id, name, prompt_path, description, is_builtin) VALUES (?1, ?2, ?3, ?4, 0)",
            params![id, new.name, new.prompt_path, new.description],
        )?;
        Ok(id)
    }

    pub fn domain_profile_delete_custom(&self, id: &str) -> Result<bool, DbError> {
        let n = self.conn().execute(
            "DELETE FROM domain_profile WHERE id = ?1 AND is_builtin = 0",
            params![id],
        )?;
        Ok(n > 0)
    }

    // --- Session ---

    pub fn session_insert(&self, new: NewSession) -> Result<String, DbError> {
        let id = Uuid::new_v4().to_string();
        self.conn().execute(
            "INSERT INTO session (id, profile_id, domain_profile_id, status, retention_mode, started_at, ended_at, notes, tags)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, ?7, ?8)",
            params![
                id,
                new.profile_id,
                new.domain_profile_id,
                new.status.as_str(),
                new.retention_mode,
                new.started_at,
                new.notes,
                new.tags,
            ],
        )?;
        Ok(id)
    }

    pub fn session_get(&self, id: &str) -> Result<Option<Session>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, profile_id, domain_profile_id, status, retention_mode, started_at, ended_at, notes, tags FROM session WHERE id = ?1",
        )?;
        let row = stmt
            .query_row(params![id], map_session_row)
            .optional()
            .map_err(DbError::from)?;
        Ok(row)
    }

    pub fn sessions_list_for_profile(&self, profile_id: &str) -> Result<Vec<Session>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, profile_id, domain_profile_id, status, retention_mode, started_at, ended_at, notes, tags
             FROM session WHERE profile_id = ?1 ORDER BY started_at DESC",
        )?;
        let rows = stmt.query_map(params![profile_id], map_session_row)?;
        collect_rows(rows)
    }

    pub fn session_update(&self, session: &Session) -> Result<bool, DbError> {
        let n = self.conn().execute(
            "UPDATE session SET domain_profile_id = ?2, status = ?3, retention_mode = ?4, started_at = ?5, ended_at = ?6, notes = ?7, tags = ?8
             WHERE id = ?1",
            params![
                session.id,
                session.domain_profile_id,
                session.status.as_str(),
                session.retention_mode,
                session.started_at,
                session.ended_at,
                session.notes,
                session.tags,
            ],
        )?;
        Ok(n > 0)
    }

    pub fn session_delete(&self, id: &str) -> Result<bool, DbError> {
        let n = self
            .conn()
            .execute("DELETE FROM session WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    // --- Transcript chunk ---

    pub fn transcript_chunk_insert(&self, new: NewTranscriptChunk) -> Result<String, DbError> {
        let id = Uuid::new_v4().to_string();
        let now = now_rfc3339();
        self.conn().execute(
            "INSERT INTO transcript_chunk (id, session_id, speaker, text, start_sec, end_sec, is_partial, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id,
                new.session_id,
                new.speaker,
                new.text,
                new.start_sec,
                new.end_sec,
                if new.is_partial { 1 } else { 0 },
                now,
            ],
        )?;
        Ok(id)
    }

    /// Upsert by stream `chunk_id` (same id for partial → final updates). Preserves `created_at` on conflict.
    pub fn transcript_chunk_upsert_stream_chunk(
        &self,
        stream_chunk_id: &str,
        new: NewTranscriptChunk,
    ) -> Result<(), DbError> {
        let now = now_rfc3339();
        self.conn().execute(
            "INSERT INTO transcript_chunk (id, session_id, speaker, text, start_sec, end_sec, is_partial, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                session_id = excluded.session_id,
                speaker = excluded.speaker,
                text = excluded.text,
                start_sec = excluded.start_sec,
                end_sec = excluded.end_sec,
                is_partial = excluded.is_partial",
            params![
                stream_chunk_id,
                new.session_id,
                new.speaker,
                new.text,
                new.start_sec,
                new.end_sec,
                if new.is_partial { 1 } else { 0 },
                now,
            ],
        )?;
        Ok(())
    }

    pub fn transcript_chunk_get(&self, id: &str) -> Result<Option<TranscriptChunk>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, session_id, speaker, text, start_sec, end_sec, is_partial, created_at FROM transcript_chunk WHERE id = ?1",
        )?;
        let row = stmt
            .query_row(params![id], map_transcript_chunk_row)
            .optional()
            .map_err(DbError::from)?;
        Ok(row)
    }

    pub fn transcript_chunks_list_for_session(
        &self,
        session_id: &str,
    ) -> Result<Vec<TranscriptChunk>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, session_id, speaker, text, start_sec, end_sec, is_partial, created_at
             FROM transcript_chunk WHERE session_id = ?1 ORDER BY start_sec ASC, created_at ASC",
        )?;
        let rows = stmt.query_map(params![session_id], map_transcript_chunk_row)?;
        collect_rows(rows)
    }

    pub fn transcript_chunk_delete(&self, id: &str) -> Result<bool, DbError> {
        let n = self
            .conn()
            .execute("DELETE FROM transcript_chunk WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    // --- Detected question ---

    pub fn detected_question_insert(&self, new: NewDetectedQuestion) -> Result<String, DbError> {
        let id = Uuid::new_v4().to_string();
        let now = now_rfc3339();
        self.conn().execute(
            "INSERT INTO detected_question (id, session_id, transcript_chunk_id, normalized_text, question_type, confidence, detection_stage, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id,
                new.session_id,
                new.transcript_chunk_id,
                new.normalized_text,
                new.question_type,
                new.confidence,
                new.detection_stage,
                now,
            ],
        )?;
        Ok(id)
    }

    pub fn detected_question_get(&self, id: &str) -> Result<Option<DetectedQuestion>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, session_id, transcript_chunk_id, normalized_text, question_type, confidence, detection_stage, created_at
             FROM detected_question WHERE id = ?1",
        )?;
        let row = stmt
            .query_row(params![id], map_detected_question_row)
            .optional()
            .map_err(DbError::from)?;
        Ok(row)
    }

    pub fn detected_questions_list_for_session(
        &self,
        session_id: &str,
    ) -> Result<Vec<DetectedQuestion>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, session_id, transcript_chunk_id, normalized_text, question_type, confidence, detection_stage, created_at
             FROM detected_question WHERE session_id = ?1 ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map(params![session_id], map_detected_question_row)?;
        collect_rows(rows)
    }

    pub fn detected_question_delete(&self, id: &str) -> Result<bool, DbError> {
        let n = self
            .conn()
            .execute("DELETE FROM detected_question WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    // --- AI response ---

    pub fn ai_response_insert(&self, new: NewAiResponse) -> Result<String, DbError> {
        let id = Uuid::new_v4().to_string();
        self.ai_response_insert_with_id(&id, new)?;
        Ok(id)
    }

    pub fn ai_response_insert_with_id(&self, id: &str, new: NewAiResponse) -> Result<(), DbError> {
        let now = now_rfc3339();
        self.conn().execute(
            "INSERT INTO ai_response (id, detected_question_id, provider, model, answer_text, advice_text, is_deep_think, prompt_tokens, completion_tokens, estimated_cost_usd, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                id,
                new.detected_question_id,
                new.provider,
                new.model,
                new.answer_text,
                new.advice_text,
                if new.is_deep_think { 1 } else { 0 },
                new.prompt_tokens,
                new.completion_tokens,
                new.estimated_cost_usd,
                now,
            ],
        )?;
        Ok(())
    }

    pub fn ai_response_get(&self, id: &str) -> Result<Option<AiResponse>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, detected_question_id, provider, model, answer_text, advice_text, is_deep_think, prompt_tokens, completion_tokens, estimated_cost_usd, created_at
             FROM ai_response WHERE id = ?1",
        )?;
        let row = stmt
            .query_row(params![id], map_ai_response_row)
            .optional()
            .map_err(DbError::from)?;
        Ok(row)
    }

    pub fn ai_responses_list_for_detected_question(
        &self,
        detected_question_id: &str,
    ) -> Result<Vec<AiResponse>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, detected_question_id, provider, model, answer_text, advice_text, is_deep_think, prompt_tokens, completion_tokens, estimated_cost_usd, created_at
             FROM ai_response WHERE detected_question_id = ?1 ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map(params![detected_question_id], map_ai_response_row)?;
        collect_rows(rows)
    }

    pub fn ai_responses_list_for_session(
        &self,
        session_id: &str,
    ) -> Result<Vec<AiResponse>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT ar.id, ar.detected_question_id, ar.provider, ar.model, ar.answer_text, ar.advice_text, ar.is_deep_think, ar.prompt_tokens, ar.completion_tokens, ar.estimated_cost_usd, ar.created_at
             FROM ai_response ar
             INNER JOIN detected_question dq ON ar.detected_question_id = dq.id
             WHERE dq.session_id = ?1
             ORDER BY ar.created_at ASC",
        )?;
        let rows = stmt.query_map(params![session_id], map_ai_response_row)?;
        collect_rows(rows)
    }

    pub fn ai_response_delete(&self, id: &str) -> Result<bool, DbError> {
        let n = self
            .conn()
            .execute("DELETE FROM ai_response WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    // --- Cost event ---

    pub fn cost_event_insert(&self, new: NewCostEvent) -> Result<String, DbError> {
        let id = Uuid::new_v4().to_string();
        let now = now_rfc3339();
        self.conn().execute(
            "INSERT INTO cost_event (id, session_id, provider, model, event_type, amount_usd, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                new.session_id,
                new.provider,
                new.model,
                new.event_type,
                new.amount_usd,
                now,
            ],
        )?;
        Ok(id)
    }

    pub fn cost_event_get(&self, id: &str) -> Result<Option<CostEvent>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, session_id, provider, model, event_type, amount_usd, created_at FROM cost_event WHERE id = ?1",
        )?;
        let row = stmt
            .query_row(params![id], map_cost_event_row)
            .optional()
            .map_err(DbError::from)?;
        Ok(row)
    }

    pub fn cost_events_list_for_session(
        &self,
        session_id: &str,
    ) -> Result<Vec<CostEvent>, DbError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, session_id, provider, model, event_type, amount_usd, created_at
             FROM cost_event WHERE session_id = ?1 ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map(params![session_id], map_cost_event_row)?;
        collect_rows(rows)
    }

    pub fn cost_events_sum_usd_for_session(&self, session_id: &str) -> Result<f64, DbError> {
        let v: Option<f64> = self.conn().query_row(
            "SELECT COALESCE(SUM(amount_usd), 0.0) FROM cost_event WHERE session_id = ?1",
            params![session_id],
            |r| r.get(0),
        )?;
        Ok(v.unwrap_or(0.0))
    }

    pub fn cost_event_delete(&self, id: &str) -> Result<bool, DbError> {
        let n = self
            .conn()
            .execute("DELETE FROM cost_event WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }
}

fn collect_rows<T>(
    rows: impl Iterator<Item = Result<T, rusqlite::Error>>,
) -> Result<Vec<T>, DbError> {
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn map_profile_row(row: &Row<'_>) -> Result<Profile, rusqlite::Error> {
    Ok(Profile {
        id: row.get(0)?,
        name: row.get(1)?,
        resume_summary: row.get(2)?,
        target_role: row.get(3)?,
        target_company: row.get(4)?,
        primary_language: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

fn map_story_card_row(row: &Row<'_>) -> Result<StoryCard, rusqlite::Error> {
    Ok(StoryCard {
        id: row.get(0)?,
        profile_id: row.get(1)?,
        title: row.get(2)?,
        situation: row.get(3)?,
        task: row.get(4)?,
        action: row.get(5)?,
        result: row.get(6)?,
        tags: row.get(7)?,
        importance: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn map_cheatsheet_row(row: &Row<'_>) -> Result<Cheatsheet, rusqlite::Error> {
    Ok(Cheatsheet {
        id: row.get(0)?,
        profile_id: row.get(1)?,
        title: row.get(2)?,
        markdown_path: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

fn map_domain_profile_row(row: &Row<'_>) -> Result<DomainProfile, rusqlite::Error> {
    let builtin_i: i32 = row.get(4)?;
    Ok(DomainProfile {
        id: row.get(0)?,
        name: row.get(1)?,
        prompt_path: row.get(2)?,
        description: row.get(3)?,
        is_builtin: builtin_i != 0,
    })
}

fn map_session_row(row: &Row<'_>) -> Result<Session, rusqlite::Error> {
    let status_raw: String = row.get(3)?;
    let status = SessionStatus::parse(&status_raw).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            3,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "session status",
            )),
        )
    })?;
    Ok(Session {
        id: row.get(0)?,
        profile_id: row.get(1)?,
        domain_profile_id: row.get(2)?,
        status,
        retention_mode: row.get(4)?,
        started_at: row.get(5)?,
        ended_at: row.get(6)?,
        notes: row.get(7)?,
        tags: row.get(8)?,
    })
}

fn map_transcript_chunk_row(row: &Row<'_>) -> Result<TranscriptChunk, rusqlite::Error> {
    let p: i32 = row.get(6)?;
    Ok(TranscriptChunk {
        id: row.get(0)?,
        session_id: row.get(1)?,
        speaker: row.get(2)?,
        text: row.get(3)?,
        start_sec: row.get(4)?,
        end_sec: row.get(5)?,
        is_partial: p != 0,
        created_at: row.get(7)?,
    })
}

fn map_detected_question_row(row: &Row<'_>) -> Result<DetectedQuestion, rusqlite::Error> {
    Ok(DetectedQuestion {
        id: row.get(0)?,
        session_id: row.get(1)?,
        transcript_chunk_id: row.get(2)?,
        normalized_text: row.get(3)?,
        question_type: row.get(4)?,
        confidence: row.get(5)?,
        detection_stage: row.get(6)?,
        created_at: row.get(7)?,
    })
}

fn map_ai_response_row(row: &Row<'_>) -> Result<AiResponse, rusqlite::Error> {
    let dt: i32 = row.get(6)?;
    Ok(AiResponse {
        id: row.get(0)?,
        detected_question_id: row.get(1)?,
        provider: row.get(2)?,
        model: row.get(3)?,
        answer_text: row.get(4)?,
        advice_text: row.get(5)?,
        is_deep_think: dt != 0,
        prompt_tokens: row.get(7)?,
        completion_tokens: row.get(8)?,
        estimated_cost_usd: row.get(9)?,
        created_at: row.get(10)?,
    })
}

fn map_cost_event_row(row: &Row<'_>) -> Result<CostEvent, rusqlite::Error> {
    Ok(CostEvent {
        id: row.get(0)?,
        session_id: row.get(1)?,
        provider: row.get(2)?,
        model: row.get(3)?,
        event_type: row.get(4)?,
        amount_usd: row.get(5)?,
        created_at: row.get(6)?,
    })
}
