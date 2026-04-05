# InterviewForge Implementation Plan

## Decisions Frozen for Start

- repo root: `C:\dev\interviewforge`
- platform priority: Windows 11
- language priority: Russian-first
- LLM routing: LiteLLM from the start
- audio scope for MVP: design for multiple sources, implement end-to-end loopback path first
- primary engineering surface: Cursor
- Claude usage later: targeted review, hard Rust bugs, architecture cleanup

## Strategy

The product should not be implemented with a single large agent prompt.

Implementation proceeds by milestone:

1. repository skeleton and control plane
2. settings and credentials
3. database and repository layer
4. shell UI with mock data
5. typed IPC and streaming contracts
6. prompt files and parser
7. mock transcript engine
8. Deepgram integration
9. multi-stage detector
10. LiteLLM router integration
11. context builder
12. hint generation and streaming UI
13. practice mode
14. review mode and markdown export
15. global hotkeys and session controls
16. reliability pass
17. benchmark and polish pass

## Engineering Rules

- use typed contracts
- keep structure flat for MVP
- keep capabilities minimal
- prefer Tauri channels for streaming
- secrets never enter SQLite
- all public claims stay tagged as target until benchmarked

## SQLite persistence (Milestone 3)

- **Default path:** `%LOCALAPPDATA%\com.interviewforge.app\interviewforge.db` via `dirs::data_local_dir` (`db::default_database_path`). Keeps the DB on local (non-roaming) Windows profile storage.
- **Migrations:** `PRAGMA user_version` increments after each applied script; SQL lives under `src-tauri/src/db/sql/` as numbered snippets. If `user_version` is greater than this build knows about, open fails with `DbError::SchemaAhead`.
- **Foreign keys:** `PRAGMA foreign_keys = ON` on every open. Sessions reference `domain_profile` with `ON DELETE RESTRICT` so built-in domains cannot be removed while sessions point at them; deleting a `profile` cascades its sessions and dependent transcript, question, response, and cost rows.
- **Builtin domains:** Seeded with `INSERT OR IGNORE` and stable ids (`builtin-behavioral`, etc.); `prompt_path` values are logical paths such as `prompts/behavioral.md` for a later resource loader to resolve.
- **Repository API:** `Db` exposes explicit CRUD-style methods per entity (no generic repository abstraction). Timestamps are RFC3339 strings; `profile_update` / `story_card_update` / `cheatsheet_update` expect the caller to set `updated_at` when mutating.
- **Integration note:** The library crate exposes `pub mod db`; wiring a single shared connection into Tauri state (for example `std::sync::Mutex<rusqlite::Connection>` or a small pool) is deferred to a later milestone.

## Tauri data IPC (Milestone 4 extension)

- **Managed state:** On startup, `Db::open_default_path()` runs in `.setup`, then `Mutex<Db>` is registered with `app.manage`. Commands take `State<'_, Mutex<Db>>` and `state.lock()` per call.
- **Permissions:** Data commands are grouped under `allow-interviewforge-data` in `permissions/interviewforge-data.toml` and enabled in `capabilities/default.json` alongside settings.
- **DTO layer:** `ipc_data.rs` maps JSON camelCase to Rust structs; `data_commands.rs` validates, maps `DbError` / SQLite constraint violations to `UiError`, and applies server-side timestamps on updates where noted in `docs/ipc-data-dto.md`.
- **Frontend:** `KnowledgeShell` uses `invoke` for CRUD and session drafts; run under `pnpm tauri dev` (plain Vite dev server has no IPC backend).

## Streaming IPC (Milestone 5)

- **Transport:** Four separate Tauri `Channel` endpoints (transcript, hint, cost, status). Registration replaces previous callbacks; see `stream_commands.rs` and `docs/stream-ipc.md`.
- **Contracts:** `stream_events.rs` + `src/contracts.ts` — JSON `kind` tag, camelCase field names, no overlap with SQLite DTOs in `ipc_data.rs`.
- **Demo:** `stream_emit_demo_fixture` emits a short sequence with `thread::sleep` for UI validation; real STT/LLM will call the same `Channel::send` paths from the pipeline later.

## Prompt files and parser (Milestone 6)

- **Loading:** `list_prompt_files` / `read_prompt_file` in `prompt_commands.rs`; dev resolves `src-tauri/../prompts`; release bundles `../prompts` via `tauri.conf.json` `bundle.resources`. See `docs/prompts-ipc.md`.
- **Parsing:** `parseHintOutput` in `src/hintOutputParse.ts` implements TYPE / ANSWER / ADVICE per `docs/spec.md` §10.2; issue codes and eval notes in `docs/prompt-output-contract.md`; golden text files under `fixtures/expected/hint-parse/`.
- **Practice UI:** список промптов, предпросмотр файла и ручной разбор сырого «ответа модели» без вызова LLM.
- **Practice + LiteLLM (Milestone 13):** `practice_register_typed_question` пишет synthetic `transcript_chunk` (speaker `practice`) + `detected_question` (`detection_stage` `typed`), затем тот же `llm_run_hint` и стрим hint/cost/status; сессия может быть `draft` / `live` / `paused` (не `ended`). Транскрипт-канал в UI не подписан — события игнорируются.

## Mock transcript engine (Milestone 7)

- **Rust:** `mock_transcript.rs` — `mock_transcript_engine_start` / `mock_transcript_engine_stop`, сценарий из нескольких реплик, симуляция `reconnecting`, запись через `Db::transcript_chunk_upsert_stream_chunk` (id = stream `chunk_id`).
- **SQLite:** отдельное соединение в потоке mock (как у будущего STT worker); сессия переводится в `live` при старте.
- **Frontend:** Live — выбор профиля/сессии, запуск/остановка mock; сброс флага «mock running» по `detail === mock_engine_idle`.

## Deepgram streaming STT (Milestone 8)

- **Rust:** `deepgram_stt.rs` — WebSocket к Deepgram Listen API; те же `TranscriptStreamEvent` и `Db::transcript_chunk_upsert_stream_chunk`, что у mock; ключ из keyring (`CredentialSlot::DeepgramApiKey`); язык из настроек.
- **Windows:** `wasapi_loopback.rs` — shared-mode loopback с устройства вывода по умолчанию (`eRender` + `AUDCLNT_STREAMFLAGS_LOOPBACK`), float32 mix → линейный ресэмплинг в 16 kHz mono → PCM16 LE в общий `UnboundedSender` вместе с `deepgram_stt_push_pcm`.
- **Команды:** `deepgram_stt_start` (опция `wasapiLoopback` — WASAPI loopback на Windows) / `deepgram_stt_stop` / `deepgram_stt_push_pcm` (PCM16 LE mono, 16 kHz; тот же канал, что и loopback).
- **Статусы:** `reconnecting`, `listening` (в т.ч. `deepgram connected`, idle `deepgram_session_idle`), `invalid_credentials` при ошибке из payload Deepgram, `stt_error` при исчерпании попыток или обрыве без отмены.
- **Frontend:** Live — параллельные кнопки Deepgram/mock с взаимным исключением; аварийная остановка и пауза/завершение сессии вызывают оба стопа.

## Question detector (Milestone 9)

- **Rust:** `question_detector.rs` — стадии A/B/C (C — трейт + `NoopStageC`), `on_final_chunk` после записи финального `transcript_chunk`.
- **Поток:** `TranscriptStreamEvent::QuestionDetected` (id строки БД, `confidence`, `detectionStage` = `A` \| `B` \| `C`); UI подсвечивает реплику по `chunkId`.
- **Демо:** `stream_emit_demo_fixture` шлёт синтетический `questionDetected` для проверки панели транскрипта.

## LiteLLM router (Milestone 10)

- **Rust:** `litellm.rs` — OpenAI-совместимый `POST …/v1/chat/completions` (blocking `reqwest`); маршрутизация моделей из `settings.json` + дефолты Haiku/Sonnet; ключ из keyring (`CredentialSlot::LitellmApiKey`), опционально.
- **Команды:** `llm_run_hint` (`llm_commands.rs`) — fast / Deep Think, стрим в `hint` + `cost` + `status`, строки `ai_response` / `cost_event`, сумма сессии через `cost_events_sum_usd_for_session`.
- **Stage C:** `LitellmStageC` в mock + Deepgram после финала чанка; `cost_event` с `event_type = llm_classifier` при успешном вызове.
- **Промпты:** общий резолвер `prompt_paths.rs` + managed `PromptsRoot` в setup; `classifier.md` / `hint.md` как file-based контракты.
- **Observability:** `observability.rs` — `on_llm_completed` как точка для Langfuse без сетевого кода в M10.

## Context builder (Milestone 11)

- **Rust:** `context_builder.rs` — единая сборка user-context для `llm_run_hint` (fast vs deep — разные char-budget константы) и укороченный путь для Stage C (`build_classifier_user_content`).
- **Источники:** профиль сессии, STAR cards (эвристический score), последние Q&A из `detected_question` + последний `ai_response`, хвост финального транскрипта; порядок секций фиксирован; пустые данные → `(none)`.
- **Документация:** `docs/context-builder.md`.

## Hint generation UX (Milestone 12)

- **Стрим:** `hintRunStarted` → чанкованные `answerDelta` / `adviceDelta` (≈44 символа) → `hintComplete`; при ошибке LiteLLM до текста — `hintFailed` + `listening` без тела ответа.
- **Live (Solid):** опциональный авто-fast после `questionDetected` (только при активном mock/Deepgram), чекбокс + `localStorage`; сброс панели подсказки при новом вопросе; фазы `idle` / `running` / `ready` / `failed`; кнопки Fast / Перегенерировать / Deep Think; бейдж типа вопроса из `questionDetected.questionType`.
- **Демо:** `stream_emit_demo_fixture` шлёт `hintRunStarted` перед дельтами.

## Review and export (Milestone 14)

- **Rust:** `review_commands.rs` — `review_bundle_for_session` собирает сессию, профиль/домен (имена), транскрипт, `detected_question` с вложенными `ai_response`, `cost_event` и сумму; `review_export_markdown` возвращает одну строку Markdown. `review_markdown.rs` — шаблон отчёта с оговоркой privacy и fenced-блоками для произвольного текста.
- **SQLite:** `data_commands::update_session_notes` обновляет только `notes` и `tags` у строки `session`.
- **Frontend:** `ReviewShell` — выбор профиля/сессии, сводка, транскрипт с бейджами partial/вопрос, карточки Q&A, таблица стоимости, сохранение заметок, кнопка скачивания `.md` через Blob (без облака).

## Review analytics (R02, post-MVP)

- **Rust:** `review_analytics.rs` — `compute_review_session_analytics` на DTO транскрипта, вопросов и `cost_event`; поле `analytics` в `ReviewBundleDto` (`ipc_data.rs`). Экспорт: секция «Локальная аналитика» в `review_markdown.rs` с явной оговоркой (описательные подсчёты, не scoring).
- **Frontend:** `ReviewShell` — блок «Структура сессии» (карточки, распределения, cost по типу, шкала `created_at`).
- **Automation:** `src/reviewAnalytics.ts` — зеркало агрегаций для `mockBackend.ts` (держать в синхроне с Rust).

## Inspect / debug (R03, post-MVP)

- **Live UI:** `LiveInspectPanel` + `inspectDebugStorage` (persist toggle в `localStorage`). Показывает активный STT, `session id`, профиль, последние status/cost/hint, счётчики строк транскрипта; обновляемые через IPC `load_app_settings` и `credential_present` (только «есть/нет» записи, без значений). Кнопки: копировать session id, копировать текстовую сводку; подсказка пути файла лога Deepgram (как в `deepgram_stt.rs`). В `AUTOMATION_MODE` — бейдж mock IPC.

## Retention presets (R04, post-MVP)

- **Rust:** `retention_preset.rs` — четыре идентификатора, строгий parse для записи, мягкий для чтения/экспорта; `review_markdown.rs` опускает разделы по пресету; **без** автоудаления строк SQLite.
- **IPC:** `CreateSessionDraftDto.retention_mode` (опционально), `update_session_retention`.
- **Frontend:** `retentionPolicy.ts` — зеркало флагов для `ReviewShell` и `mockBackend.renderReviewMarkdown`; выбор при создании черновика в `KnowledgeShell`, смена на `LiveShell`.
- **Документация:** `docs/retention-presets.md`.

## Release polish / first public RC (R05)

- **Rail:** `App.tsx` — блок «С чего начать», тег «данные локально».
- **Настройки:** `SettingsForm` — чеклист перед первым запуском (`settings-rc-checklist`).
- **Live:** пользовательский `shell-lead`, технич. строка `live-shell-lead-tech`, `LiveControlBar` — кнопка «Подготовить Live», пустое состояние без профиля.
- **Остальные оболочки:** уточнённые lead / пустые состояния в `PracticeShell`, `ReviewShell`, `KnowledgeShell`; `index.html` `lang="ru"`.

## Session controls and hotkeys (Milestone 15)

- **Live:** строка статуса сессии + STT в `LiveControlBar`; «Подготовить Live» только из `idle`; «Пауза» при активном mock/Deepgram; «Возобновить STT» после паузы по последнему движку (`localStorage` `interviewforge.lastSttEngine`). Горячие клавиши при **фокусе окна** и **не** в поле ввода: Esc — авария (стоп STT + сброс и перерегистрация каналов); Ctrl+Shift+S — переключение STT; Ctrl+Shift+D / R — Deep Think / перегенерация при тех же условиях, что и кнопки.
- **Поверх окон:** `App.tsx` + `@tauri-apps/api/window` `setAlwaysOnTop`, чекбокс в rail, Ctrl+Shift+H; персист `interviewforge.alwaysOnTop`; capabilities `core:window:allow-set-always-on-top` и `allow-is-always-on-top`.
- **Practice:** Esc и кнопка — сброс IPC-каналов подсказки без mock/Deepgram; Ctrl+Shift+D/R как в Live для LLM.

## Observability rollout

- Promptfoo: active for prompt and output-contract baseline checks (automation lane).
- Langfuse: optional Rust-side fire-and-forget ingestion on LLM completion when `LANGFUSE_*` env vars are set; see `docs/langfuse.md`.
- Sentry: optional Rust init when `SENTRY_DSN` is set; optional browser init when `VITE_SENTRY_DSN` is visible to Vite; CLI vars (`SENTRY_ORG`, etc.) do not enable capture alone — see `docs/sentry.md` and `docs/runtime-observability.md`.

## Benchmark and polish (Milestone 17)

- **Rust dependencies:** `docs/rust-dependency-security.md` — `cargo deny` policy in `src-tauri/deny.toml`; local `pnpm rust:deps`; CI runs deny + audit after Clippy.
- **Smoke:** `docs/smoke-checks.md` — fast `pnpm smoke` (Vite build + `cargo check` + `cargo test`); CI-parity `pnpm verify` adds Promptfoo + **mock-backed** Playwright (`pnpm test:automation`); manual/runtime table + real stack: `docs/runtime-bringup.md` and `docs/verification-lanes.md`.
- **Benchmarks:** `docs/benchmarks.md` — measurement policy, area table, results log template, links to Promptfoo and smoke.
- **Copy/compliance:** UI aligns with `docs/copy-sheet.md` (no stealth positioning; assistant ≠ autonomous answers); spec numbers stay **target** until the benchmarks log has **measured** rows.
- **Residual risks:** Listed briefly in `docs/smoke-checks.md` (API dependence, detector accuracy, WASAPI, observability optional, user legal responsibility).
