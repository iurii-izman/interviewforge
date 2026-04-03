# InterviewForge Task Backlog

## Milestone 1. Repository Skeleton and Rules

- scaffold Tauri 2 + Solid.js + TypeScript + pnpm
- create base directories for app, docs, prompts and fixtures
- create README, AGENTS and Cursor rules
- keep the app buildable without business logic

## Milestone 2. Settings and Credentials

- define typed settings models
- persist non-secret settings
- add Windows Credential Vault abstraction
- add settings UI and validation

## Milestone 3. Database and Repository Layer

- [x] define SQLite schema and migrations
- [x] implement repositories for core entities
- [x] seed builtin domain profiles

## Milestone 4. Core Shell UI

- [x] implement Live Mode shell
- [x] implement Sidebar shell (база знаний: профиль, STAR, шпаргалки, домены, сессии)
- [x] implement Practice and Review shells
- [x] wire live stream UI with demo fixture (mock session controls)

## Milestone 5. IPC and Streaming Contracts

- [x] define typed backend/frontend contracts (stream payloads + TS mirrors)
- [x] implement transcript/hint/cost/status streams (Channel register + demo fixture)
- [x] use Tauri channels for high-frequency paths

## Milestone 6. Prompt Files and Parser

- [x] add prompt file loading (`list_prompt_files`, `read_prompt_file`, `bundle.resources`)
- [x] add parser for TYPE / ANSWER / ADVICE output (`parseHintOutput`, `docs/prompt-output-contract.md`)
- [x] handle malformed output safely (`issues[]`, фикстуры в `fixtures/expected/hint-parse/`)
- [x] add initial Promptfoo contract checks (`promptfooconfig.yaml`, `docs/promptfoo.md`)

## Milestone 7. Mock Transcript Engine

- [x] implement realistic simulated transcript flow (partial/final, reconnecting status)
- [x] persist transcript data (`transcript_chunk_upsert_stream_chunk` + фоновый поток с отдельным подключением к SQLite)
- [x] support reconnect and status changes + стоп через `mock_transcript_engine_stop` / UI Live

## Milestone 8. Deepgram Integration

- [x] WebSocket client (`wss://api.deepgram.com/v1/listen`), Nova-3, interim + SQLite upserts (`transcript_chunk_upsert_stream_chunk`)
- [x] reconnect/backoff + status phases (`reconnecting`, `invalid_credentials` from API errors, `stt_error` on terminal failure); idle detail `deepgram_session_idle`
- [x] commands `deepgram_stt_start` / `deepgram_stt_stop` / `deepgram_stt_push_pcm`; mutual exclusion with mock STT; capability `allow-interviewforge-deepgram`
- [x] WASAPI loopback (Windows) → тот же PCM-канал, что и `deepgram_stt_push_pcm` (`wasapiLoopback` в `deepgram_stt_start`)

## Milestone 9. Question Detector

- [x] Stage A heuristics (`question_detector::stage_a` — `?`, question words, fillers, min length)
- [x] Stage B lightweight scoring (`stage_b` + prior final chunks context)
- [x] Stage C pluggable trait (`StageCClassifier`, `NoopStageC` until LiteLLM / M10)
- [x] persist `detected_question` + emit `TranscriptStreamEvent::questionDetected`; wired after final chunks in mock + Deepgram

## Milestone 10. LiteLLM Integration

- [x] add routing config (settings + keyring + defaults in `litellm.rs`)
- [x] implement fast hint path (`llm_run_hint` + `hint.md` + domain prompt)
- [x] implement deep think path (same command, `deepThink: true`, separate model + `llm_deep_think` cost type)
- [x] persist cost and model metadata (`cost_event`, `ai_response`, stream line items)
- [x] Stage C classifier via LiteLLM + `classifier.md`; Langfuse hook stub (`observability.rs`) for next step

## Milestone 11. Context Builder

- [x] retrieve relevant story cards (heuristic scoring + char budgets)
- [x] add domain profile and recent Q&A packing (`context_builder.rs`, stable section order)
- [x] enforce budget discipline (explicit `budgets::*` constants; fast vs deep)
- [x] Stage C uses bounded builder path when DB available (`build_classifier_user_content`)

## Milestone 12. Hint Generation

- [x] trigger hint generation from detected questions (optional auto fast after `questionDetected` while STT active)
- [x] render streaming answer and advice (chunked deltas + `hintRunStarted` / `hintFailed` / `hintComplete`)
- [x] add regenerate and deep think actions (explicit UX + transparency copy)

## Milestone 13. Practice Mode

- allow typed question input
- reuse prompt contracts and context logic

## Milestone 14. Review and Export

- implement post-session report
- add markdown export
- show transcript, questions, hints and cost summary

## Milestone 15. Hotkeys and Session Controls

- add start/stop
- add pause
- add deep think
- add regenerate
- add always-on-top
- add emergency stop

## Milestone 16. Reliability

- STT reconnect handling
- LLM timeout and fallback handling
- invalid credential handling
- rate limit handling
- circuit breaker
- integrate Sentry once runtime flows are mature enough

## Milestone 17. Benchmark and Polish

- add smoke checks
- add benchmark helper notes
- validate copy and compliance wording
