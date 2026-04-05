//! MVP markdown export for session review (local file, no cloud).

use crate::ipc_data::{ReviewBundleDto, ReviewNamedCountDto};
use crate::retention_preset::RetentionPreset;

fn fence_body(s: &str) -> String {
    s.replace("```", "'''")
}

fn opt_or_dash(o: Option<&str>) -> &str {
    o.filter(|s| !s.is_empty()).unwrap_or("—")
}

fn preset_ru_label(p: RetentionPreset) -> &'static str {
    match p {
        RetentionPreset::Default => "Полная запись (default)",
        RetentionPreset::KeepSummaryDropTranscript => "Краткая запись без сырого транскрипта",
        RetentionPreset::KeepTranscriptLocal => "Транскрипт только локально (не в файл)",
        RetentionPreset::MinimalSessionRecord => "Минимальная запись (метаданные и стоимость)",
    }
}

/// Renders a conservative Markdown document: fenced blocks for free text to avoid layout breaks.
pub fn render_review_markdown(bundle: &ReviewBundleDto) -> String {
    let preset = RetentionPreset::parse_relaxed(&bundle.session.retention_mode);
    let mut out = String::new();
    out.push_str("# InterviewForge — разбор сессии\n\n");
    out.push_str(
        "> Локальный экспорт из SQLite на вашей машине. **API-ключи и секреты не включаются.** ",
    );
    out.push_str("Текст транскрипта и подсказок мог обрабатываться у выбранных вами провайдеров (STT/LLM).\n\n");

    out.push_str("## Сводка\n\n");
    out.push_str(&format!("- **ID сессии:** `{}`\n", bundle.session.id));
    out.push_str(&format!(
        "- **Пресет хранения (локально):** `{}` — {}\n",
        preset.as_str(),
        preset_ru_label(preset)
    ));
    out.push_str(&format!("- **Профиль:** {}\n", bundle.profile_name));
    out.push_str(&format!("- **Домен:** {}\n", bundle.domain_name));
    out.push_str(&format!("- **Статус:** {}\n", bundle.session.status));
    out.push_str(&format!("- **Начало:** {}\n", bundle.session.started_at));
    if let Some(ref e) = bundle.session.ended_at {
        if !e.is_empty() {
            out.push_str(&format!("- **Окончание:** {e}\n"));
        }
    }
    out.push_str(&format!(
        "- **Оценка суммы (cost_event в SQLite):** ${:.4} USD\n\n",
        bundle.cost_total_usd
    ));

    out.push_str("## Локальная аналитика (SQLite)\n\n");
    out.push_str(
        "_Ниже — только подсчёты по сохранённым строкам: без оценки «качества ответа» и без сравнения с другими кандидатами._\n\n",
    );
    if matches!(preset, RetentionPreset::MinimalSessionRecord) {
        out.push_str(
            "_При пресете «Минимальная запись» далее в файле намеренно опущены тексты транскрипта, вопросов и подсказок; числа ниже по-прежнему отражают фактическое содержимое SQLite на диске._\n\n",
        );
    }
    let a = &bundle.analytics;
    let span_label = a
        .transcript_timeline_span_sec
        .map(|s| format!("{s:.1}"))
        .unwrap_or_else(|| "н/д".to_string());
    out.push_str(&format!(
        "- **Транскрипт:** {} чанков (final: {}, partial: {}), ~{} символов, диапазон таймкодов {} с (по чанкам), {} различных speaker-меток\n",
        a.transcript_chunk_count,
        a.transcript_final_chunk_count,
        a.transcript_partial_chunk_count,
        a.transcript_total_chars,
        span_label,
        a.transcript_distinct_speakers
    ));
    out.push_str(&format!(
        "- **Зафиксированные вопросы:** {}; с сохранённым ответом ассистента: {}; без ответа: {}; fast/regenerate: {}; Deep Think: {}\n",
        a.detected_question_count,
        a.questions_with_any_saved_response,
        a.questions_without_saved_response,
        a.questions_with_fast_hint_response,
        a.questions_with_deep_think_response
    ));
    out.push_str(&format!(
        "- **Сохранённые ответы ассистента (ai_response):** всего {}; fast/regenerate: {}; Deep Think: {}\n",
        a.ai_response_total_count, a.ai_response_fast_count, a.ai_response_deep_think_count
    ));
    if let Some(r) = a.hint_coverage_ratio {
        out.push_str(&format!(
            "- **Покрытие подсказками:** {:.0}% зафиксированных вопросов имеют ≥1 сохранённый ответ ассистента\n",
            r * 100.0
        ));
    } else {
        out.push_str("- **Покрытие подсказками:** н/д (нет зафиксированных вопросов)\n");
    }
    if let Some(c) = a.detection_confidence_average {
        out.push_str(&format!(
            "- **Средняя уверенность детектора (эвристика):** {:.2}\n",
            c
        ));
    } else {
        out.push_str("- **Средняя уверенность детектора:** н/д\n");
    }
    if a.question_type_counts.is_empty() {
        out.push_str("- **Распределение по типу вопроса:** _(нет)_\n");
    } else {
        out.push_str("- **Распределение по типу вопроса:** ");
        out.push_str(
            &a.question_type_counts
                .iter()
                .map(|ReviewNamedCountDto { key, count }| format!("`{}` × {}", fence_body(key), count))
                .collect::<Vec<_>>()
                .join("; "),
        );
        out.push('\n');
    }
    if a.detection_stage_counts.is_empty() {
        out.push_str("- **Этапы детекции:** _(нет)_\n");
    } else {
        out.push_str("- **Этапы детекции:** ");
        out.push_str(
            &a.detection_stage_counts
                .iter()
                .map(|ReviewNamedCountDto { key, count }| format!("`{}` × {}", fence_body(key), count))
                .collect::<Vec<_>>()
                .join("; "),
        );
        out.push('\n');
    }
    out.push_str("- **Стоимость по типу cost_event:**\n");
    if a.cost_by_event_type.is_empty() {
        out.push_str("  - _(нет записей)_\n");
    } else {
        for row in &a.cost_by_event_type {
            let et = fence_body(&row.event_type).replace('|', "/");
            out.push_str(&format!(
                "  - `{}`: ${:.4} USD ({} событ.)\n",
                et, row.total_usd, row.event_count
            ));
        }
    }
    let t = &a.timeline;
    out.push_str(&format!(
        "- **Временная шкала (created_at в SQLite):** транскрипт {} → {}; вопросы {} → {}; cost {} → {}\n\n",
        opt_or_dash(t.first_transcript_chunk_at.as_deref()),
        opt_or_dash(t.last_transcript_chunk_at.as_deref()),
        opt_or_dash(t.first_detected_question_at.as_deref()),
        opt_or_dash(t.last_detected_question_at.as_deref()),
        opt_or_dash(t.first_cost_event_at.as_deref()),
        opt_or_dash(t.last_cost_event_at.as_deref()),
    ));

    let notes = bundle.session.notes.trim();
    if !notes.is_empty() {
        out.push_str("## Заметки\n\n");
        out.push_str("```text\n");
        out.push_str(&fence_body(notes));
        out.push_str("\n```\n\n");
    }

    let tags = bundle.session.tags.trim();
    if !tags.is_empty() {
        out.push_str("## Теги\n\n");
        out.push_str("```text\n");
        out.push_str(&fence_body(tags));
        out.push_str("\n```\n\n");
    }

    out.push_str("## Транскрипт\n\n");
    if !preset.export_includes_transcript() {
        out.push_str(
            "_Раздел не заполнен: по выбранному пресету хранения текст сырого транскрипта в экспорт не включается (данные могут оставаться в локальной SQLite)._ \n\n",
        );
    } else if bundle.transcript.is_empty() {
        out.push_str("_(нет строк транскрипта)_\n\n");
    } else {
        for c in &bundle.transcript {
            let partial = if c.is_partial { "partial" } else { "final" };
            out.push_str(&format!(
                "### {} · {:.1}s–{:.1}s · {}\n\n",
                c.speaker, c.start_sec, c.end_sec, partial
            ));
            out.push_str("```text\n");
            out.push_str(&fence_body(&c.text));
            out.push_str("\n```\n\n");
        }
    }

    out.push_str("## Вопросы и подсказки\n\n");
    if bundle.questions.is_empty() {
        out.push_str("_(нет зафиксированных вопросов)_\n\n");
    } else {
        for (i, q) in bundle.questions.iter().enumerate() {
            out.push_str(&format!(
                "### Вопрос {} · {} · этап {}\n\n",
                i + 1,
                q.question_type,
                q.detection_stage
            ));
            out.push_str(&format!(
                "- **Уверенность:** {:.2} · **chunk:** `{}`\n",
                q.confidence, q.transcript_chunk_id
            ));
            if preset.export_includes_question_text() {
                out.push_str("- **Текст:**\n\n```text\n");
                out.push_str(&fence_body(&q.normalized_text));
                out.push_str("\n```\n\n");
            } else {
                out.push_str("- **Текст:** _не включён в экспорт (пресет «Минимальная запись»)_\n\n");
            }

            if q.responses.is_empty() {
                out.push_str("_Ответов ассистента нет._\n\n");
            } else {
                for (j, r) in q.responses.iter().enumerate() {
                    let dt = if r.is_deep_think {
                        "Deep Think"
                    } else {
                        "fast / regenerate"
                    };
                    out.push_str(&format!(
                        "#### Ответ {} · {} · {} · {}\n\n",
                        j + 1,
                        r.provider,
                        r.model,
                        dt
                    ));
                    out.push_str(&format!(
                        "- Токены: in {} / out {} · **~${:.4}**\n\n",
                        r.prompt_tokens, r.completion_tokens, r.estimated_cost_usd
                    ));
                    if preset.export_includes_hint_bodies() {
                        out.push_str("**[ANSWER]**\n\n```text\n");
                        out.push_str(&fence_body(&r.answer_text));
                        out.push_str("\n```\n\n**[ADVICE]**\n\n```text\n");
                        out.push_str(&fence_body(&r.advice_text));
                        out.push_str("\n```\n\n");
                    } else {
                        out.push_str(
                            "**[ANSWER] / [ADVICE]:** _тексты подсказки не включены в экспорт (пресет «Минимальная запись»)_\n\n",
                        );
                    }
                }
            }
        }
    }

    out.push_str("## События стоимости\n\n");
    if bundle.cost_events.is_empty() {
        out.push_str("_(нет записей cost_event)_\n\n");
    } else {
        out.push_str("| Время | Тип | Провайдер | Модель | USD |\n");
        out.push_str("| --- | --- | --- | --- | --- |\n");
        for e in &bundle.cost_events {
            let et = fence_body(&e.event_type).replace('|', "/");
            let prov = fence_body(&e.provider).replace('|', "/");
            let m = fence_body(&e.model).replace('|', "/");
            out.push_str(&format!(
                "| {} | {} | {} | {} | {:.4} |\n",
                e.created_at, et, prov, m, e.amount_usd
            ));
        }
        out.push('\n');
    }

    out.push_str("---\n\n*Сгенерировано InterviewForge (MVP export).*\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc_data::{
        AiResponseReviewDto, CostEventReviewDto, DetectedQuestionReviewDto, ReviewCostByEventTypeDto,
        ReviewSessionAnalyticsDto, ReviewSessionTimelineDto, SessionDto, TranscriptChunkReviewDto,
    };
    use crate::retention_preset::RetentionPreset;

    fn empty_analytics() -> ReviewSessionAnalyticsDto {
        ReviewSessionAnalyticsDto {
            transcript_chunk_count: 0,
            transcript_final_chunk_count: 0,
            transcript_partial_chunk_count: 0,
            transcript_total_chars: 0,
            transcript_timeline_span_sec: None,
            transcript_distinct_speakers: 0,
            detected_question_count: 0,
            questions_with_any_saved_response: 0,
            questions_with_fast_hint_response: 0,
            questions_with_deep_think_response: 0,
            questions_without_saved_response: 0,
            ai_response_total_count: 0,
            ai_response_fast_count: 0,
            ai_response_deep_think_count: 0,
            hint_coverage_ratio: None,
            question_type_counts: vec![],
            detection_stage_counts: vec![],
            cost_by_event_type: vec![],
            detection_confidence_average: None,
            timeline: ReviewSessionTimelineDto {
                first_transcript_chunk_at: None,
                last_transcript_chunk_at: None,
                first_detected_question_at: None,
                last_detected_question_at: None,
                first_cost_event_at: None,
                last_cost_event_at: None,
            },
        }
    }

    fn sample_bundle(retention: &str) -> ReviewBundleDto {
        ReviewBundleDto {
            session: SessionDto {
                id: "s1".to_string(),
                profile_id: "p1".to_string(),
                domain_profile_id: "d1".to_string(),
                status: "ended".to_string(),
                retention_mode: retention.to_string(),
                started_at: "2026-01-01T00:00:00Z".to_string(),
                ended_at: None,
                notes: String::new(),
                tags: String::new(),
            },
            profile_name: "P".to_string(),
            domain_name: "D".to_string(),
            transcript: vec![TranscriptChunkReviewDto {
                id: "c1".to_string(),
                speaker: "iv".to_string(),
                text: "SECRET_TRANSCRIPT".to_string(),
                start_sec: 0.0,
                end_sec: 1.0,
                is_partial: false,
                created_at: "2026-01-01T00:00:01Z".to_string(),
            }],
            questions: vec![DetectedQuestionReviewDto {
                id: "q1".to_string(),
                transcript_chunk_id: "c1".to_string(),
                normalized_text: "SECRET_QUESTION".to_string(),
                question_type: "Behavioral".to_string(),
                confidence: 0.9,
                detection_stage: "A".to_string(),
                created_at: "2026-01-01T00:00:02Z".to_string(),
                responses: vec![AiResponseReviewDto {
                    id: "a1".to_string(),
                    detected_question_id: "q1".to_string(),
                    provider: "litellm".to_string(),
                    model: "m".to_string(),
                    answer_text: "SECRET_ANSWER".to_string(),
                    advice_text: "SECRET_ADVICE".to_string(),
                    is_deep_think: false,
                    prompt_tokens: 1,
                    completion_tokens: 2,
                    estimated_cost_usd: 0.01,
                    created_at: "2026-01-01T00:00:03Z".to_string(),
                }],
            }],
            cost_events: vec![CostEventReviewDto {
                id: "e1".to_string(),
                provider: "litellm".to_string(),
                model: "m".to_string(),
                event_type: "llm_hint".to_string(),
                amount_usd: 0.01,
                created_at: "2026-01-01T00:00:04Z".to_string(),
            }],
            cost_total_usd: 0.01,
            analytics: {
                let mut a = empty_analytics();
                a.transcript_chunk_count = 1;
                a.detected_question_count = 1;
                a.cost_by_event_type = vec![ReviewCostByEventTypeDto {
                    event_type: "llm_hint".to_string(),
                    total_usd: 0.01,
                    event_count: 1,
                }];
                a
            },
        }
    }

    #[test]
    fn export_default_includes_transcript_and_hints() {
        let md = render_review_markdown(&sample_bundle(RetentionPreset::STORED_DEFAULT));
        assert!(md.contains("SECRET_TRANSCRIPT"));
        assert!(md.contains("SECRET_ANSWER"));
    }

    #[test]
    fn export_keep_transcript_local_omits_transcript_only() {
        let md = render_review_markdown(&sample_bundle(RetentionPreset::STORED_KEEP_LOCAL));
        assert!(!md.contains("SECRET_TRANSCRIPT"));
        assert!(md.contains("SECRET_QUESTION"));
        assert!(md.contains("SECRET_ANSWER"));
    }

    #[test]
    fn export_minimal_omits_question_and_hint_bodies() {
        let md = render_review_markdown(&sample_bundle(RetentionPreset::STORED_MINIMAL));
        assert!(!md.contains("SECRET_TRANSCRIPT"));
        assert!(!md.contains("SECRET_QUESTION"));
        assert!(!md.contains("SECRET_ANSWER"));
        assert!(!md.contains("SECRET_ADVICE"));
        assert!(md.contains("llm_hint"));
    }
}
