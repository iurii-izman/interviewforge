//! Budgeted context assembly for LiteLLM hint / deep-think / Stage C (Milestone 11).
//! Char budgets are a pragmatic proxy for token limits (~2k / ~4k target in `docs/spec.md` §9.2).

use crate::db::{
    AiResponse, Db, DbError, DetectedQuestion, Profile, Session, StoryCard, TranscriptChunk,
};

// --- Explicit budgets (characters, UTF-8 safe) --------------------------------

pub mod budgets {
    /// Fast hint: tighter packing.
    pub const FAST_PROFILE_CHARS: usize = 520;
    pub const FAST_STORIES_CHARS: usize = 2800;
    pub const FAST_QA_CHARS: usize = 1400;
    pub const FAST_TRANSCRIPT_CHARS: usize = 2200;
    pub const FAST_MAX_STORY_CARDS: usize = 3;
    pub const FAST_MAX_QA_PAIRS: usize = 4;
    pub const FAST_TRANSCRIPT_MAX_LINES: usize = 14;

    /// Deep Think: wider caps, same section order.
    pub const DEEP_PROFILE_CHARS: usize = 960;
    pub const DEEP_STORIES_CHARS: usize = 6200;
    pub const DEEP_QA_CHARS: usize = 3400;
    pub const DEEP_TRANSCRIPT_CHARS: usize = 4800;
    pub const DEEP_MAX_STORY_CARDS: usize = 6;
    pub const DEEP_MAX_QA_PAIRS: usize = 8;
    pub const DEEP_TRANSCRIPT_MAX_LINES: usize = 28;

    /// Stage C: minimal add-on cost; profile one-liner + bounded prior lines only.
    pub const CLASSIFIER_PROFILE_CHARS: usize = 200;
    pub const CLASSIFIER_PRIOR_TOTAL_CHARS: usize = 960;
    pub const CLASSIFIER_SINGLE_LINE_MAX_CHARS: usize = 220;
}

#[derive(Debug, Clone)]
pub struct AssembledUserContext {
    pub text: String,
    /// Section label → rendered character count (for debug / future telemetry / M12+).
    #[allow(dead_code)]
    pub section_stats: Vec<(&'static str, usize)>,
}

struct PackParams {
    profile_max: usize,
    stories_max: usize,
    qa_max: usize,
    transcript_max: usize,
    max_story_cards: usize,
    max_qa_pairs: usize,
    transcript_max_lines: usize,
}

impl PackParams {
    fn for_fast() -> Self {
        Self {
            profile_max: budgets::FAST_PROFILE_CHARS,
            stories_max: budgets::FAST_STORIES_CHARS,
            qa_max: budgets::FAST_QA_CHARS,
            transcript_max: budgets::FAST_TRANSCRIPT_CHARS,
            max_story_cards: budgets::FAST_MAX_STORY_CARDS,
            max_qa_pairs: budgets::FAST_MAX_QA_PAIRS,
            transcript_max_lines: budgets::FAST_TRANSCRIPT_MAX_LINES,
        }
    }

    fn for_deep() -> Self {
        Self {
            profile_max: budgets::DEEP_PROFILE_CHARS,
            stories_max: budgets::DEEP_STORIES_CHARS,
            qa_max: budgets::DEEP_QA_CHARS,
            transcript_max: budgets::DEEP_TRANSCRIPT_CHARS,
            max_story_cards: budgets::DEEP_MAX_STORY_CARDS,
            max_qa_pairs: budgets::DEEP_MAX_QA_PAIRS,
            transcript_max_lines: budgets::DEEP_TRANSCRIPT_MAX_LINES,
        }
    }
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out = String::with_capacity(max_chars.saturating_add(3));
    for (i, c) in s.chars().enumerate() {
        if i >= max_chars.saturating_sub(1) {
            out.push('…');
            break;
        }
        out.push(c);
    }
    out
}

fn significant_tokens(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    lower
        .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
        .map(str::trim)
        .filter(|t| t.len() > 2)
        .map(|t| t.to_string())
        .collect()
}

/// MVP relevance: overlap of query tokens with card text + light tag bonus.
pub fn score_story_card(card: &StoryCard, query: &str) -> i32 {
    let mut score: i32 = 0;
    let qtok = significant_tokens(query);
    if qtok.is_empty() {
        return card.importance;
    }

    let mut hay = String::new();
    hay.push_str(&card.title);
    hay.push(' ');
    hay.push_str(&card.situation);
    hay.push(' ');
    hay.push_str(&card.task);
    hay.push(' ');
    hay.push_str(&card.action);
    hay.push(' ');
    hay.push_str(&card.result);
    hay.push(' ');
    hay.push_str(&card.tags);
    let hay_l = hay.to_lowercase();

    for t in &qtok {
        if hay_l.contains(t) {
            score += 3;
        }
    }

    let tag_l = card.tags.to_lowercase();
    for t in &qtok {
        if tag_l.contains(t) {
            score += 2;
        }
    }

    score + card.importance
}

fn pack_profile_block(profile: &Profile, max_chars: usize) -> String {
    let mut parts = Vec::new();
    let role = profile.target_role.trim();
    let co = profile.target_company.trim();
    if !role.is_empty() {
        parts.push(format!("Role: {role}"));
    }
    if !co.is_empty() {
        parts.push(format!("Company focus: {co}"));
    }
    let rs = profile.resume_summary.trim();
    if !rs.is_empty() {
        parts.push(format!(
            "Resume summary (excerpt): {}",
            truncate_chars(rs, max_chars.saturating_sub(80).max(120))
        ));
    }
    let s = parts.join("\n");
    truncate_chars(&s, max_chars)
}

fn format_story_card(card: &StoryCard) -> String {
    format!(
        "#### {}\nTags: {}\n- **S:** {}\n- **T:** {}\n- **A:** {}\n- **R:** {}",
        card.title.trim(),
        card.tags.trim(),
        card.situation.trim(),
        card.task.trim(),
        card.action.trim(),
        card.result.trim()
    )
}

#[allow(clippy::explicit_counter_loop)]
fn pack_story_cards(
    cards: &[StoryCard],
    scores: &[i32],
    max_cards: usize,
    budget: usize,
) -> String {
    let mut order: Vec<usize> = (0..cards.len()).collect();
    order.sort_by(|&a, &b| {
        scores[b]
            .cmp(&scores[a])
            .then_with(|| cards[b].importance.cmp(&cards[a].importance))
    });

    let mut out = String::new();
    let mut n = 0usize;
    for &idx in &order {
        if n >= max_cards {
            break;
        }
        let block = format_story_card(&cards[idx]);
        let sep = if out.is_empty() { "" } else { "\n\n" };
        let candidate = format!("{sep}{block}");
        if out.chars().count() + candidate.chars().count() > budget {
            if out.is_empty() {
                out.push_str(&truncate_chars(&block, budget));
            }
            break;
        }
        out.push_str(&candidate);
        n += 1;
    }
    out
}

fn latest_ai_response(db: &Db, dq_id: &str) -> Result<Option<AiResponse>, DbError> {
    let mut rows = db.ai_responses_list_for_detected_question(dq_id)?;
    Ok(rows.pop())
}

#[allow(clippy::explicit_counter_loop)]
fn pack_qa_memory(
    db: &Db,
    session_id: &str,
    exclude_question_id: &str,
    max_pairs: usize,
    budget: usize,
) -> Result<String, DbError> {
    let mut questions = db.detected_questions_list_for_session(session_id)?;
    questions.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    let mut pairs: Vec<(DetectedQuestion, AiResponse)> = Vec::new();
    for dq in questions {
        if dq.id == exclude_question_id {
            continue;
        }
        if let Some(ar) = latest_ai_response(db, &dq.id)? {
            pairs.push((dq, ar));
        }
    }

    // Newest first in the block (conversation memory from the end).
    let mut out = String::new();
    let mut count = 0usize;
    for (dq, ar) in pairs.into_iter().rev() {
        if count >= max_pairs {
            break;
        }
        let a_short = truncate_chars(ar.answer_text.trim(), 420);
        let adv_short = truncate_chars(ar.advice_text.trim(), 160);
        let block = format!(
            "**Q:** {}\n**A (hint excerpt):** {}\n**Advice:** {}",
            dq.normalized_text, a_short, adv_short
        );
        let sep = if out.is_empty() { "" } else { "\n\n---\n\n" };
        let candidate = format!("{sep}{block}");
        if out.chars().count() + candidate.chars().count() > budget {
            break;
        }
        out.push_str(&candidate);
        count += 1;
    }
    Ok(out)
}

fn final_transcript_lines(
    db: &Db,
    session_id: &str,
    max_lines: usize,
) -> Result<Vec<String>, DbError> {
    let mut chunks: Vec<TranscriptChunk> = db
        .transcript_chunks_list_for_session(session_id)?
        .into_iter()
        .filter(|c| !c.is_partial)
        .collect();
    chunks.sort_by(|a, b| {
        a.start_sec
            .partial_cmp(&b.start_sec)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let n = max_lines.min(chunks.len());
    let tail: Vec<TranscriptChunk> = chunks.into_iter().rev().take(n).collect();
    Ok(tail
        .into_iter()
        .rev()
        .map(|c| format!("[{}] {}", c.speaker, c.text))
        .collect())
}

/// Keep chronological order; drop **oldest** lines first if over char budget.
fn pack_transcript(lines: &[String], char_budget: usize) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let mut window: Vec<&String> = lines.iter().collect();
    loop {
        let joined = window
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let n = joined.chars().count();
        if n <= char_budget || window.len() <= 1 {
            return if n <= char_budget {
                joined
            } else {
                truncate_chars(&joined, char_budget)
            };
        }
        window.remove(0);
    }
}

/// Assembles the **user** message body for `llm_run_hint` (domain + hint.md stay in system).
pub fn build_hint_user_context(
    db: &Db,
    session: &Session,
    current_question_id: &str,
    current_question_text: &str,
    deep_think: bool,
) -> Result<AssembledUserContext, DbError> {
    let p = if deep_think {
        PackParams::for_deep()
    } else {
        PackParams::for_fast()
    };

    let profile_opt = db.profile_get(&session.profile_id)?;
    let profile_block = profile_opt
        .as_ref()
        .map(|pr| pack_profile_block(pr, p.profile_max))
        .unwrap_or_else(|| "(no profile row for this session)".to_string());

    let cards = db.story_cards_list_for_profile(&session.profile_id)?;
    let query = match &profile_opt {
        Some(pr) if !pr.target_role.trim().is_empty() => {
            format!("{} {}", current_question_text, pr.target_role)
        }
        _ => current_question_text.to_string(),
    };
    let scores: Vec<i32> = cards.iter().map(|c| score_story_card(c, &query)).collect();
    let stories_block = if cards.is_empty() {
        String::new()
    } else {
        pack_story_cards(&cards, &scores, p.max_story_cards, p.stories_max)
    };

    let qa_block = pack_qa_memory(
        db,
        &session.id,
        current_question_id,
        p.max_qa_pairs,
        p.qa_max,
    )?;

    let lines = final_transcript_lines(db, &session.id, p.transcript_max_lines)?;
    let transcript_block = pack_transcript(&lines, p.transcript_max);

    let mut text = String::new();
    let mut stats: Vec<(&'static str, usize)> = Vec::new();

    macro_rules! push_section {
        ($title:expr, $body:expr) => {
            let body = $body;
            let display = if body.trim().is_empty() {
                "(none)".to_string()
            } else {
                body
            };
            let sec = format!("### {}\n{}\n", $title, display);
            stats.push(($title, display.chars().count()));
            text.push_str(&sec);
        };
    }

    push_section!("Profile snapshot", profile_block);
    push_section!("Relevant STAR story cards", stories_block);
    push_section!("Recent Q&A in this session", qa_block);
    push_section!(
        "Recent final transcript (oldest → newest)",
        transcript_block
    );

    let qsec = format!(
        "### Current question (normalized)\n{}\n",
        current_question_text.trim()
    );
    stats.push(("Current question", current_question_text.chars().count()));
    text.push_str(&qsec);

    text.push_str(
        "\nProduce the live hint strictly as [TYPE], [ANSWER], [ADVICE] per hint.md. \
Ground bullets in the profile and STAR cards when relevant; do not invent facts or metrics.\n",
    );

    Ok(AssembledUserContext {
        text,
        section_stats: stats,
    })
}

/// Compact user payload for Stage C — same module, minimal budgets (only when DB/session available).
pub fn build_classifier_user_content(
    db: &Db,
    session_id: &str,
    prior_final_lines: &[String],
    current_line: &str,
) -> String {
    let profile_hint = db
        .session_get(session_id)
        .ok()
        .flatten()
        .and_then(|s| db.profile_get(&s.profile_id).ok().flatten())
        .map(|p| {
            let role = p.target_role.trim();
            let co = p.target_company.trim();
            let mut s = String::new();
            if !role.is_empty() {
                s.push_str("Candidate role: ");
                s.push_str(&truncate_chars(role, 80));
            }
            if !co.is_empty() {
                if !s.is_empty() {
                    s.push_str(" @ ");
                }
                s.push_str(&truncate_chars(co, 80));
            }
            truncate_chars(&s, budgets::CLASSIFIER_PROFILE_CHARS)
        })
        .filter(|s| !s.is_empty());

    let mut ctx_lines: Vec<String> = Vec::new();
    let mut used = 0usize;
    for line in prior_final_lines {
        let t = truncate_chars(line, budgets::CLASSIFIER_SINGLE_LINE_MAX_CHARS);
        let add = t.chars().count() + if ctx_lines.is_empty() { 0 } else { 1 };
        if used + add > budgets::CLASSIFIER_PRIOR_TOTAL_CHARS {
            break;
        }
        ctx_lines.push(t);
        used += add;
    }
    let ctx_block = if ctx_lines.is_empty() {
        "(none)".to_string()
    } else {
        ctx_lines.join("\n")
    };

    let mut out = String::new();
    out.push_str("Context (previous final lines, oldest first):\n");
    out.push_str(&ctx_block);
    if let Some(ph) = profile_hint {
        out.push_str("\n\nSession hint (non-secret): ");
        out.push_str(&ph);
    }
    out.push_str("\n\nCurrent line:\n");
    out.push_str(current_line.trim());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_prefers_overlap() {
        let c = StoryCard {
            id: "1".into(),
            profile_id: "p".into(),
            title: "API outage".into(),
            situation: "Production API down".into(),
            task: "Restore SLA".into(),
            action: "Rolled back deploy".into(),
            result: "Recovered".into(),
            tags: "api, incident".into(),
            importance: 1,
            updated_at: "".into(),
        };
        let s = score_story_card(&c, "Tell me about an API incident");
        assert!(s > 5);
    }

    #[test]
    fn transcript_drops_oldest() {
        let lines: Vec<String> = (0..10).map(|i| format!("[x] {i}")).collect();
        let packed = pack_transcript(&lines, 24);
        assert!(packed.contains('9'));
        assert!(!packed.contains("[x] 0"));
    }
}
