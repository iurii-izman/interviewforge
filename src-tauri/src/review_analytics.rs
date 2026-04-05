//! Local review aggregates from SQLite-backed DTOs (R02). Descriptive only — no scoring.

use std::collections::{HashMap, HashSet};

use crate::ipc_data::{
    CostEventReviewDto, DetectedQuestionReviewDto, ReviewCostByEventTypeDto, ReviewNamedCountDto,
    ReviewSessionAnalyticsDto, ReviewSessionTimelineDto, TranscriptChunkReviewDto,
};

fn sorted_named_counts(map: HashMap<String, usize>) -> Vec<ReviewNamedCountDto> {
    let mut pairs: Vec<_> = map.into_iter().collect();
    pairs.sort_by(|a, b| a.0.cmp(&b.0));
    pairs
        .into_iter()
        .map(|(key, count)| ReviewNamedCountDto { key, count })
        .collect()
}

/// Builds analytics from the same vectors that populate [`crate::ipc_data::ReviewBundleDto`].
pub fn compute_review_session_analytics(
    transcript: &[TranscriptChunkReviewDto],
    questions: &[DetectedQuestionReviewDto],
    cost_events: &[CostEventReviewDto],
) -> ReviewSessionAnalyticsDto {
    let transcript_chunk_count = transcript.len();
    let transcript_final_chunk_count = transcript.iter().filter(|c| !c.is_partial).count();
    let transcript_partial_chunk_count = transcript_chunk_count - transcript_final_chunk_count;
    let transcript_total_chars: usize = transcript.iter().map(|c| c.text.chars().count()).sum();

    let transcript_timeline_span_sec = if transcript.is_empty() {
        None
    } else {
        let min_start = transcript
            .iter()
            .map(|c| c.start_sec)
            .fold(f64::INFINITY, f64::min);
        let max_end = transcript
            .iter()
            .map(|c| c.end_sec)
            .fold(f64::NEG_INFINITY, f64::max);
        if min_start.is_finite() && max_end.is_finite() && max_end >= min_start {
            Some(max_end - min_start)
        } else {
            None
        }
    };

    let transcript_distinct_speakers = transcript
        .iter()
        .map(|c| c.speaker.as_str())
        .collect::<HashSet<_>>()
        .len();

    let detected_question_count = questions.len();

    let mut questions_with_any_saved_response = 0usize;
    let mut questions_with_fast_hint_response = 0usize;
    let mut questions_with_deep_think_response = 0usize;
    let mut ai_response_total_count = 0usize;
    let mut ai_response_fast_count = 0usize;
    let mut ai_response_deep_think_count = 0usize;

    let mut type_counts: HashMap<String, usize> = HashMap::new();
    let mut stage_counts: HashMap<String, usize> = HashMap::new();
    let mut confidence_sum = 0f64;

    for q in questions {
        *type_counts.entry(q.question_type.clone()).or_insert(0) += 1;
        *stage_counts.entry(q.detection_stage.clone()).or_insert(0) += 1;
        confidence_sum += q.confidence;

        let mut has_any = false;
        let mut has_fast = false;
        let mut has_deep = false;
        for r in &q.responses {
            ai_response_total_count += 1;
            has_any = true;
            if r.is_deep_think {
                ai_response_deep_think_count += 1;
                has_deep = true;
            } else {
                ai_response_fast_count += 1;
                has_fast = true;
            }
        }
        if has_any {
            questions_with_any_saved_response += 1;
        }
        if has_fast {
            questions_with_fast_hint_response += 1;
        }
        if has_deep {
            questions_with_deep_think_response += 1;
        }
    }

    let questions_without_saved_response =
        detected_question_count.saturating_sub(questions_with_any_saved_response);

    let hint_coverage_ratio = if detected_question_count > 0 {
        Some(questions_with_any_saved_response as f64 / detected_question_count as f64)
    } else {
        None
    };

    let detection_confidence_average = if detected_question_count > 0 {
        Some(confidence_sum / detected_question_count as f64)
    } else {
        None
    };

    let mut cost_map: HashMap<String, (f64, usize)> = HashMap::new();
    for e in cost_events {
        let entry = cost_map.entry(e.event_type.clone()).or_insert((0.0, 0));
        entry.0 += e.amount_usd;
        entry.1 += 1;
    }
    let mut cost_pairs: Vec<_> = cost_map.into_iter().collect();
    cost_pairs.sort_by(|a, b| a.0.cmp(&b.0));
    let cost_by_event_type: Vec<ReviewCostByEventTypeDto> = cost_pairs
        .into_iter()
        .map(|(event_type, (total_usd, event_count))| ReviewCostByEventTypeDto {
            event_type,
            total_usd,
            event_count,
        })
        .collect();

    let first_transcript_chunk_at = transcript
        .iter()
        .map(|c| c.created_at.as_str())
        .min()
        .map(str::to_string);
    let last_transcript_chunk_at = transcript
        .iter()
        .map(|c| c.created_at.as_str())
        .max()
        .map(str::to_string);
    let first_detected_question_at = questions
        .iter()
        .map(|q| q.created_at.as_str())
        .min()
        .map(str::to_string);
    let last_detected_question_at = questions
        .iter()
        .map(|q| q.created_at.as_str())
        .max()
        .map(str::to_string);
    let first_cost_event_at = cost_events
        .iter()
        .map(|e| e.created_at.as_str())
        .min()
        .map(str::to_string);
    let last_cost_event_at = cost_events
        .iter()
        .map(|e| e.created_at.as_str())
        .max()
        .map(str::to_string);

    let timeline = ReviewSessionTimelineDto {
        first_transcript_chunk_at,
        last_transcript_chunk_at,
        first_detected_question_at,
        last_detected_question_at,
        first_cost_event_at,
        last_cost_event_at,
    };

    ReviewSessionAnalyticsDto {
        transcript_chunk_count,
        transcript_final_chunk_count,
        transcript_partial_chunk_count,
        transcript_total_chars,
        transcript_timeline_span_sec,
        transcript_distinct_speakers,
        detected_question_count,
        questions_with_any_saved_response,
        questions_with_fast_hint_response,
        questions_with_deep_think_response,
        questions_without_saved_response,
        ai_response_total_count,
        ai_response_fast_count,
        ai_response_deep_think_count,
        hint_coverage_ratio,
        question_type_counts: sorted_named_counts(type_counts),
        detection_stage_counts: sorted_named_counts(stage_counts),
        cost_by_event_type,
        detection_confidence_average,
        timeline,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc_data::{
        AiResponseReviewDto, CostEventReviewDto, DetectedQuestionReviewDto, TranscriptChunkReviewDto,
    };

    fn chunk(
        id: &str,
        partial: bool,
        start: f64,
        end: f64,
        speaker: &str,
        text: &str,
    ) -> TranscriptChunkReviewDto {
        TranscriptChunkReviewDto {
            id: id.to_string(),
            speaker: speaker.to_string(),
            text: text.to_string(),
            start_sec: start,
            end_sec: end,
            is_partial: partial,
            created_at: "2026-01-02T10:00:00Z".to_string(),
        }
    }

    fn question(
        id: &str,
        qtype: &str,
        stage: &str,
        responses: Vec<AiResponseReviewDto>,
    ) -> DetectedQuestionReviewDto {
        DetectedQuestionReviewDto {
            id: id.to_string(),
            transcript_chunk_id: "c1".to_string(),
            normalized_text: "Q?".to_string(),
            question_type: qtype.to_string(),
            confidence: 0.8,
            detection_stage: stage.to_string(),
            created_at: "2026-01-02T10:01:00Z".to_string(),
            responses,
        }
    }

    fn response(deep: bool) -> AiResponseReviewDto {
        AiResponseReviewDto {
            id: "r1".to_string(),
            detected_question_id: "q1".to_string(),
            provider: "litellm".to_string(),
            model: "m".to_string(),
            answer_text: "a".to_string(),
            advice_text: "b".to_string(),
            is_deep_think: deep,
            prompt_tokens: 1,
            completion_tokens: 1,
            estimated_cost_usd: 0.01,
            created_at: "2026-01-02T10:02:00Z".to_string(),
        }
    }

    #[test]
    fn coverage_and_cost_aggregates() {
        let transcript = vec![
            chunk("1", false, 0.0, 2.0, "a", "hi"),
            chunk("2", true, 2.0, 3.0, "b", "x"),
        ];
        let questions = vec![
            question("q1", "Behavioral", "A", vec![response(false)]),
            question("q2", "Technical", "B", vec![]),
        ];
        let cost_events = vec![
            CostEventReviewDto {
                id: "e1".to_string(),
                provider: "litellm".to_string(),
                model: "m".to_string(),
                event_type: "llm_hint".to_string(),
                amount_usd: 0.1,
                created_at: "2026-01-02T10:03:00Z".to_string(),
            },
            CostEventReviewDto {
                id: "e2".to_string(),
                provider: "litellm".to_string(),
                model: "m".to_string(),
                event_type: "llm_hint".to_string(),
                amount_usd: 0.2,
                created_at: "2026-01-02T10:04:00Z".to_string(),
            },
            CostEventReviewDto {
                id: "e3".to_string(),
                provider: "litellm".to_string(),
                model: "m2".to_string(),
                event_type: "llm_classifier".to_string(),
                amount_usd: 0.05,
                created_at: "2026-01-02T10:05:00Z".to_string(),
            },
        ];
        let a = compute_review_session_analytics(&transcript, &questions, &cost_events);
        assert_eq!(a.transcript_chunk_count, 2);
        assert_eq!(a.transcript_final_chunk_count, 1);
        assert_eq!(a.transcript_partial_chunk_count, 1);
        assert_eq!(a.transcript_distinct_speakers, 2);
        assert_eq!(a.detected_question_count, 2);
        assert_eq!(a.questions_with_any_saved_response, 1);
        assert_eq!(a.questions_without_saved_response, 1);
        assert!((a.hint_coverage_ratio.unwrap() - 0.5).abs() < 1e-9);
        assert_eq!(a.cost_by_event_type.len(), 2);
        let hint = a
            .cost_by_event_type
            .iter()
            .find(|x| x.event_type == "llm_hint")
            .unwrap();
        assert!((hint.total_usd - 0.3).abs() < 1e-9);
        assert_eq!(hint.event_count, 2);
    }
}
