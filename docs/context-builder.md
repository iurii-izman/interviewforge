# Context builder (Milestone 11)

## Role

Assembles **bounded** text for LiteLLM calls so hints and the Stage C classifier receive only predictable, relevant slices of local data. Implementation: `src-tauri/src/context_builder.rs`.

## Hint / Deep Think (`llm_run_hint`)

**System message** (unchanged): active domain markdown file + `hint.md`.

**User message** sections — **fixed order**:

1. Profile snapshot (role, company, resume summary excerpt)
2. Relevant STAR story cards (scored, then packed)
3. Recent Q&A in this session (prior `detected_question` + latest `ai_response`, newest first)
4. Recent final transcript (chronological, **tail** of session; oldest lines dropped first if over budget)
5. Current question (normalized)
6. Closing instruction for `[TYPE]` / `[ANSWER]` / `[ADVICE]`

**Budgets** are explicit **character** caps in `context_builder::budgets` (pragmatic proxy for ~2k / ~4k token targets in `docs/spec.md` §9.2). **Deep Think** uses larger caps than **fast hint** for every section.

**Story retrieval** is MVP-heuristic: token overlap between the question (+ role string when present) and STAR fields/tags, plus `importance` as tie-breaker. No embedding / ranking framework.

**Degradation**: missing profile row, no cards, no prior Q&A, or empty transcript → section shows `(none)`; the call still proceeds.

`AssembledUserContext::section_stats` holds per-section character counts for future UI/debug (M12+).

## Stage C classifier

Uses the same module with **minimal** budgets: bounded prior final lines + optional one-line role/company hint from SQLite. If the DB cannot be opened, the client falls back to the pre–M11 user-message shape.

## Non-goals (this milestone)

- Cheatsheet fragments, vision, or semantic search across files
- Langfuse payloads (hook remains in `observability.rs`)
