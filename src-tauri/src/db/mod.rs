//! SQLite persistence: schema migrations, models, and explicit repository methods.
//! API keys and OAuth tokens stay in the OS credential store, not here.

mod models;
mod repos;

pub use models::*;

use rusqlite::Connection;

use std::path::{Path, PathBuf};

const SERVICE_DIR: &str = "com.interviewforge.app";
const DB_FILE: &str = "interviewforge.db";

const MIGRATIONS: &[&str] = &[include_str!("sql/001_initial.sql")];

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("SQLITE: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),
    #[error("SCHEMA_AHEAD: database user_version {0} is newer than this build")]
    SchemaAhead(i32),
    #[error("INVALID_SESSION_STATUS: {0}")]
    InvalidSessionStatus(String),
}

/// Owns a single SQLite connection; enable `foreign_keys` on open and apply migrations.
pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn open_in_memory() -> Result<Self, DbError> {
        let conn = Connection::open_in_memory()?;
        Self::finish_open(conn)
    }

    /// Opens (or creates) the database under the OS-local app data directory (Windows-first).
    pub fn open_default_path() -> Result<Self, DbError> {
        let path = default_database_path()?;
        Self::open_path(path)
    }

    pub fn open_path(path: impl AsRef<Path>) -> Result<Self, DbError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        Self::finish_open(conn)
    }

    fn finish_open(conn: Connection) -> Result<Self, DbError> {
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        migrate(&conn)?;
        seed_builtin_domain_profiles(&conn)?;
        Ok(Self { conn })
    }

    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }
}

fn migrate(conn: &Connection) -> Result<(), DbError> {
    let current: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let latest = i32::try_from(MIGRATIONS.len()).map_err(|_| DbError::SchemaAhead(current))?;
    if current > latest {
        return Err(DbError::SchemaAhead(current));
    }
    for (idx, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        conn.execute_batch(sql)?;
        let next = i32::try_from(idx + 1).map_err(|_| DbError::SchemaAhead(current))?;
        conn.pragma_update(None, "user_version", next)?;
    }
    Ok(())
}

fn seed_builtin_domain_profiles(conn: &Connection) -> Result<(), DbError> {
    for (id, name, prompt_path, description) in builtin_domain_rows() {
        conn.execute(
            "INSERT OR IGNORE INTO domain_profile (id, name, prompt_path, description, is_builtin) VALUES (?1, ?2, ?3, ?4, 1)",
            rusqlite::params![id, name, prompt_path, description],
        )?;
    }
    Ok(())
}

fn builtin_domain_rows() -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    &[
        (
            "builtin-behavioral",
            "Behavioral",
            "prompts/behavioral.md",
            "HR and behavioral interview framing (file-based prompt).",
        ),
        (
            "builtin-technical-crm",
            "Technical CRM",
            "prompts/technical-crm.md",
            "Bitrix24, 1C, CRM architecture topics (file-based prompt).",
        ),
        (
            "builtin-coding",
            "Coding",
            "prompts/coding.md",
            "Live coding interviews (file-based prompt).",
        ),
        (
            "builtin-case-study",
            "Case study",
            "prompts/case-study.md",
            "Business case interviews (file-based prompt).",
        ),
    ]
}

pub fn default_database_path() -> Result<PathBuf, std::io::Error> {
    let base = dirs::data_local_dir().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "data_local_dir_unavailable")
    })?;
    Ok(base.join(SERVICE_DIR).join(DB_FILE))
}

pub(crate) fn now_rfc3339() -> String {
    use chrono::{SecondsFormat, Utc};
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;

    #[test]
    fn migrates_and_seeds_domain_profiles() {
        let db = Db::open_in_memory().expect("db");
        let n: i32 = db
            .conn()
            .query_row(
                "SELECT COUNT(*) FROM domain_profile WHERE is_builtin = 1",
                [],
                |r| r.get(0),
            )
            .expect("count");
        assert_eq!(n, 4);

        let v: i32 = db
            .conn()
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .expect("version");
        assert_eq!(v, 1);
    }

    #[test]
    fn profile_session_transcript_question_response_cost_roundtrip() {
        let db = Db::open_in_memory().expect("db");

        let pid = db.profile_insert(new_test_profile()).expect("profile");
        let sid = db
            .session_insert(NewSession {
                profile_id: pid.clone(),
                domain_profile_id: "builtin-behavioral".to_string(),
                status: SessionStatus::Live,
                retention_mode: "default".to_string(),
                started_at: now_rfc3339(),
                notes: String::new(),
                tags: String::new(),
            })
            .expect("session");

        let cid = db
            .transcript_chunk_insert(NewTranscriptChunk {
                session_id: sid.clone(),
                speaker: "interviewer".to_string(),
                text: "Tell me about a time you disagreed with a teammate.".to_string(),
                start_sec: 0.0,
                end_sec: 2.5,
                is_partial: false,
            })
            .expect("chunk");

        let qid = db
            .detected_question_insert(NewDetectedQuestion {
                session_id: sid.clone(),
                transcript_chunk_id: cid.clone(),
                normalized_text: "disagreed with teammate".to_string(),
                question_type: "Behavioral".to_string(),
                confidence: 0.9,
                detection_stage: "A".to_string(),
            })
            .expect("question");

        let aid = db
            .ai_response_insert(NewAiResponse {
                detected_question_id: qid.clone(),
                provider: "litellm".to_string(),
                model: "claude-haiku-4-5-20251001".to_string(),
                answer_text: "• Example bullet".to_string(),
                advice_text: "Keep STAR tight.".to_string(),
                is_deep_think: false,
                prompt_tokens: 10,
                completion_tokens: 20,
                estimated_cost_usd: 0.0001,
            })
            .expect("ai");

        let stream_cid = "stream-chunk-upsert-1".to_string();
        db.transcript_chunk_upsert_stream_chunk(
            &stream_cid,
            NewTranscriptChunk {
                session_id: sid.clone(),
                speaker: "interviewer".to_string(),
                text: "partial".to_string(),
                start_sec: 0.0,
                end_sec: 0.5,
                is_partial: true,
            },
        )
        .expect("upsert partial");
        db.transcript_chunk_upsert_stream_chunk(
            &stream_cid,
            NewTranscriptChunk {
                session_id: sid.clone(),
                speaker: "interviewer".to_string(),
                text: "partial final text".to_string(),
                start_sec: 0.0,
                end_sec: 1.0,
                is_partial: false,
            },
        )
        .expect("upsert final");
        let upserted = db
            .transcript_chunk_get(&stream_cid)
            .expect("get")
            .expect("row");
        assert!(!upserted.is_partial);
        assert_eq!(upserted.text, "partial final text");

        db.cost_event_insert(NewCostEvent {
            session_id: sid.clone(),
            provider: "litellm".to_string(),
            model: "claude-haiku-4-5-20251001".to_string(),
            event_type: "llm_hint".to_string(),
            amount_usd: 0.0001,
        })
        .expect("cost");

        let p = db.profile_get(&pid).expect("get profile").expect("some");
        assert_eq!(p.name, "Test profile");

        let s = db.session_get(&sid).expect("get session").expect("some");
        assert_eq!(s.status, SessionStatus::Live);

        let chunks = db.transcript_chunks_list_for_session(&sid).expect("chunks");
        assert_eq!(chunks.len(), 2);

        let qs = db.detected_questions_list_for_session(&sid).expect("qs");
        assert_eq!(qs.len(), 1);

        let ars = db.ai_responses_list_for_session(&sid).expect("ars");
        assert_eq!(ars.len(), 1);
        assert_eq!(ars[0].id, aid);

        let costs = db.cost_events_list_for_session(&sid).expect("costs");
        assert_eq!(costs.len(), 1);

        db.conn()
            .execute("DELETE FROM profile WHERE id = ?1", params![pid])
            .expect("cascade delete");
    }

    fn new_test_profile() -> NewProfile {
        NewProfile {
            name: "Test profile".to_string(),
            resume_summary: "Summary".to_string(),
            target_role: "Engineer".to_string(),
            target_company: "ACME".to_string(),
            primary_language: "ru".to_string(),
        }
    }
}
