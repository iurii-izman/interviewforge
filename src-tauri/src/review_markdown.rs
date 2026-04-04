//! MVP markdown export for session review (local file, no cloud).

use crate::ipc_data::ReviewBundleDto;

fn fence_body(s: &str) -> String {
    s.replace("```", "'''")
}

/// Renders a conservative Markdown document: fenced blocks for free text to avoid layout breaks.
pub fn render_review_markdown(bundle: &ReviewBundleDto) -> String {
    let mut out = String::new();
    out.push_str("# InterviewForge — разбор сессии\n\n");
    out.push_str(
        "> Локальный экспорт из SQLite на вашей машине. **API-ключи и секреты не включаются.** ",
    );
    out.push_str("Текст транскрипта и подсказок мог обрабатываться у выбранных вами провайдеров (STT/LLM).\n\n");

    out.push_str("## Сводка\n\n");
    out.push_str(&format!("- **ID сессии:** `{}`\n", bundle.session.id));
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
    if bundle.transcript.is_empty() {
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
            out.push_str("- **Текст:**\n\n```text\n");
            out.push_str(&fence_body(&q.normalized_text));
            out.push_str("\n```\n\n");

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
                    out.push_str("**[ANSWER]**\n\n```text\n");
                    out.push_str(&fence_body(&r.answer_text));
                    out.push_str("\n```\n\n**[ADVICE]**\n\n```text\n");
                    out.push_str(&fence_body(&r.advice_text));
                    out.push_str("\n```\n\n");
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
