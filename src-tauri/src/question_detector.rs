//! Multi-stage question detector (Milestone 9): Stage A heuristics, Stage B scoring, Stage C classifier hook.
//! Runs on **final** transcript chunks only; conservative bias (low false positives).

use tauri::ipc::Channel;

use crate::db::{Db, DbError, NewCostEvent, NewDetectedQuestion};
use crate::observability::{on_llm_completed, LlmObservation};
use crate::stream_events::{CostStreamEvent, TranscriptStreamEvent};

// --- Stage A ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageAResult {
    /// High confidence not a question — stop pipeline.
    ClearNotQuestion,
    /// High confidence question — finalize with stage A.
    ClearQuestion,
    /// Needs Stage B (and maybe C).
    Ambiguous,
}

const MIN_CHARS_FOR_QUESTION: usize = 10;

fn is_filler_only(lower: &str) -> bool {
    let t = lower.trim().trim_matches(|c: char| c == '.' || c == ',' || c == '…');
    matches!(
        t,
        "ну"
            | "ага"
            | "угу"
            | "ок"
            | "окей"
            | "okay"
            | "ok"
            | "yeah"
            | "yep"
            | "well"
            | "эм"
            | "мм"
            | "hm"
            | "hmm"
    )
}

fn ends_with_question_mark(s: &str) -> bool {
    s.trim_end()
        .trim_end_matches(|c: char| c.is_ascii_punctuation() && c != '?')
        .ends_with('?')
}

fn has_question_word(lower: &str) -> bool {
    const WORDS: &[&str] = &[
        "что ",
        " что ",
        "как ",
        " как ",
        "почему",
        "зачем",
        "где ",
        " где ",
        "когда",
        "кто ",
        " кто ",
        "какой",
        "какая",
        "какие",
        "можно ли",
        "не могли бы",
        "расскаж",
        "объясн",
        "поделитесь",
        "tell me",
        "what ",
        " how ",
        " why ",
        " when ",
        " where ",
        " who ",
        " whose ",
        " which ",
        "could you",
        "can you",
        "would you",
        "do you",
        "did you",
        "are you",
        "is it",
        "have you",
        "will you",
    ];
    let padded = format!(" {lower} ");
    WORDS.iter().any(|w| padded.contains(w))
}

/// Stage A — cheap heuristics (spec §8).
pub fn stage_a(text: &str) -> StageAResult {
    let t = text.trim();
    if t.is_empty() {
        return StageAResult::ClearNotQuestion;
    }
    let lower = t.to_lowercase();
    if is_filler_only(&lower) {
        return StageAResult::ClearNotQuestion;
    }

    let qmark = ends_with_question_mark(t);
    let qlen = t.chars().count();

    if qlen < 4 {
        return StageAResult::ClearNotQuestion;
    }

    if qmark && qlen >= MIN_CHARS_FOR_QUESTION {
        return StageAResult::ClearQuestion;
    }

    if qmark && qlen < MIN_CHARS_FOR_QUESTION {
        return StageAResult::Ambiguous;
    }

    if has_question_word(&lower) {
        return StageAResult::Ambiguous;
    }

    StageAResult::ClearNotQuestion
}

// --- Stage B ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StageBResult {
    Question(f64),
    NotQuestion(f64),
    StillAmbiguous(f64),
}

/// Lightweight scoring for ambiguous lines (spec §8).
pub fn stage_b(text: &str, prev_final_texts: &[String]) -> StageBResult {
    let lower = text.to_lowercase();
    let mut score: f64 = 0.0;
    let qlen = text.chars().count();

    if has_question_word(&lower) {
        score += 0.36;
        if qlen > 20 {
            score += 0.24;
        }
    }
    if ends_with_question_mark(text.trim()) {
        score += 0.28;
    }

    let prev_chars: usize = prev_final_texts.iter().map(|s| s.chars().count()).sum();
    if prev_chars >= 200 {
        score += 0.18;
    } else if prev_chars >= 80 {
        score += 0.08;
    }

    // Imperative / interview-style openings
    if lower.contains("опишите")
        || lower.contains("приведите")
        || lower.contains("describe")
        || lower.contains("explain")
        || lower.contains("walk me")
    {
        score += 0.12;
    }

    const HI: f64 = 0.55;
    const LO: f64 = 0.30;
    if score >= HI {
        StageBResult::Question(score.min(0.95))
    } else if score <= LO {
        StageBResult::NotQuestion(score)
    } else {
        StageBResult::StillAmbiguous(score)
    }
}

// --- Stage C (pluggable; LiteLLM in Milestone 10) ---------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StageCOutcome {
    Question(f64),
    NotQuestion(f64),
}

/// Token/cost metadata for a Stage C LLM call (SQLite `cost_event` + future Langfuse).
#[derive(Debug, Clone)]
pub struct StageCCallMeta {
    pub provider: String,
    pub model: String,
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub estimated_cost_usd: f64,
}

/// Classifier for `STILL_AMBIGUOUS` only. `None` = unavailable → treat as not a question (conservative).
pub trait StageCClassifier: Send + Sync {
    fn classify(
        &self,
        session_id: &str,
        context: &[String],
        text: &str,
    ) -> Option<(StageCOutcome, StageCCallMeta)>;
}

/// Placeholder for tests or builds that disable Stage C LLM calls.
#[derive(Debug, Clone, Copy, Default)]
#[allow(dead_code)]
pub struct NoopStageC;

impl StageCClassifier for NoopStageC {
    fn classify(
        &self,
        _session_id: &str,
        _context: &[String],
        _text: &str,
    ) -> Option<(StageCOutcome, StageCCallMeta)> {
        None
    }
}

// --- Question type (coarse) -------------------------------------------------

fn infer_question_type(text: &str) -> &'static str {
    let l = text.to_lowercase();
    if l.contains("bug")
        || l.contains("code")
        || l.contains("api")
        || l.contains("sql")
        || l.contains("алгоритм")
        || l.contains("deploy")
        || l.contains("рефактор")
    {
        return "technical";
    }
    if l.contains("ситуация")
        || l.contains("конфликт")
        || l.contains("команда")
        || l.contains("star")
        || l.contains("tell me about")
        || l.contains("biggest mistake")
    {
        return "behavioral";
    }
    if l.contains("уточн")
        || l.contains("clarif")
        || l.contains("именно вы")
        || l.contains("what do you mean")
    {
        return "clarification";
    }
    "unknown"
}

fn normalize_text(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn recent_final_texts(
    db: &Db,
    session_id: &str,
    exclude_chunk_id: &str,
) -> Result<Vec<String>, DbError> {
    let mut finals: Vec<_> = db
        .transcript_chunks_list_for_session(session_id)?
        .into_iter()
        .filter(|c| !c.is_partial && c.id != exclude_chunk_id)
        .collect();
    finals.sort_by(|a, b| {
        a.start_sec
            .partial_cmp(&b.start_sec)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(finals
        .into_iter()
        .rev()
        .take(3)
        .map(|c| c.text)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect())
}

/// After a **final** chunk is persisted, optionally insert `detected_question` and emit `QuestionDetected`.
pub fn on_final_chunk<C: StageCClassifier + ?Sized>(
    db: &Db,
    tx: &Channel<TranscriptStreamEvent>,
    cost_tx: Option<&Channel<CostStreamEvent>>,
    session_id: &str,
    chunk_id: &str,
    text: &str,
    _speaker: &str,
    classifier: &C,
) -> Result<(), String> {
    let normalized = normalize_text(text);
    if normalized.is_empty() {
        return Ok(());
    }

    let ctx = recent_final_texts(db, session_id, chunk_id).map_err(|e| e.to_string())?;

    let (confidence, stage_decided) = match stage_a(text) {
        StageAResult::ClearNotQuestion => return Ok(()),
        StageAResult::ClearQuestion => (0.88_f64, "A"),
        StageAResult::Ambiguous => match stage_b(text, &ctx) {
            StageBResult::Question(s) => (s, "B"),
            StageBResult::NotQuestion(_) => return Ok(()),
            StageBResult::StillAmbiguous(_s) => {
                match classifier.classify(session_id, &ctx, text) {
                    None => return Ok(()),
                    Some((outcome, meta)) => {
                        let _ = db.cost_event_insert(NewCostEvent {
                            session_id: session_id.into(),
                            provider: meta.provider.clone(),
                            model: meta.model.clone(),
                            event_type: "llm_classifier".into(),
                            amount_usd: meta.estimated_cost_usd,
                        });
                        if let Some(ch) = cost_tx {
                            let total = db
                                .cost_events_sum_usd_for_session(session_id)
                                .unwrap_or(0.0);
                            let _ = ch.send(CostStreamEvent::LineItem {
                                session_id: session_id.into(),
                                amount_usd: meta.estimated_cost_usd,
                                event_type: "llm_classifier".into(),
                                provider: meta.provider.clone(),
                                model: meta.model.clone(),
                            });
                            let _ = ch.send(CostStreamEvent::SessionTotal {
                                session_id: session_id.into(),
                                total_usd: total,
                                currency: "USD".into(),
                            });
                        }
                        on_llm_completed(&LlmObservation {
                            path_type: "classifier",
                            session_id: session_id.into(),
                            detected_question_id: None,
                            provider: meta.provider,
                            model: meta.model,
                            prompt_tokens: meta.prompt_tokens,
                            completion_tokens: meta.completion_tokens,
                            estimated_cost_usd: meta.estimated_cost_usd,
                        });
                        match outcome {
                            StageCOutcome::Question(c) => (c, "C"),
                            StageCOutcome::NotQuestion(_) => return Ok(()),
                        }
                    }
                }
            }
        },
    };

    let qtype = infer_question_type(text);
    let dq_id = db
        .detected_question_insert(NewDetectedQuestion {
            session_id: session_id.into(),
            transcript_chunk_id: chunk_id.into(),
            normalized_text: normalized.clone(),
            question_type: qtype.into(),
            confidence,
            detection_stage: stage_decided.into(),
        })
        .map_err(|e| e.to_string())?;

    tx.send(TranscriptStreamEvent::QuestionDetected {
        session_id: session_id.into(),
        chunk_id: chunk_id.into(),
        detected_question_id: dq_id,
        normalized_text: normalized,
        confidence,
        detection_stage: stage_decided.into(),
        question_type: qtype.into(),
    })
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_a_clear_question_with_mark() {
        assert_eq!(
            stage_a("Расскажите про самый сложный проект в вашей карьере?"),
            StageAResult::ClearQuestion
        );
    }

    #[test]
    fn stage_a_clear_not_filler() {
        assert_eq!(stage_a("Ну"), StageAResult::ClearNotQuestion);
    }

    #[test]
    fn stage_a_ambiguous_how_without_mark() {
        assert_eq!(
            stage_a("Как вы расставляли приоритеты, когда сроки сдвигались"),
            StageAResult::Ambiguous
        );
    }

    #[test]
    fn stage_b_question_with_context() {
        let ctx = vec!["Долгое вступление интервьюера ".repeat(15)];
        let r = stage_b("Как вы расставляли приоритеты, когда сроки сдвигались", &ctx);
        assert!(matches!(r, StageBResult::Question(_)));
    }

    #[test]
    fn pipeline_skips_clear_not() {
        assert_eq!(stage_a("ага"), StageAResult::ClearNotQuestion);
    }
}
