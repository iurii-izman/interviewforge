# Streaming IPC (Tauri Channel)

## Scope

High-frequency updates use **Tauri `Channel`**, not `invoke` CRUD. Payloads are defined in `src-tauri/src/stream_events.rs` and mirrored in `src/contracts.ts` as discriminated unions (`kind` + camelCase fields).

SQLite persistence for transcripts, cost rows, etc. remains in separate commands (`data_commands`); the stream layer only carries **live UI updates**.

## Commands

| Command | Role |
|--------|------|
| `register_stream_channels` | Accepts four JS `Channel` ids (`transcript`, `hint`, `cost`, `status`) and stores Rust `Channel` endpoints in managed `StreamHub`. |
| `clear_stream_channels` | Drops all endpoints (stops sending to the previous callbacks). |
| `stream_emit_demo_fixture` | Sends a deterministic sequence for UI wiring; no STT/LLM/DB. |

## Payload shapes (JSON)

All events are **internally tagged** with `kind` (camelCase variant names).

- **Transcript:** `partialChunk`, `finalChunk`, `questionDetected` (после вставки в `detected_question`), `cleared`
- **Hint:** `hintRunStarted` (`hintId`, `isDeepThink`), `hintFailed` (`code`), `answerDelta`, `adviceDelta`, `segmentComplete`, `hintComplete`
- **Cost:** `sessionTotal`, `lineItem`
- **Status:** `phase` — `phase`, `detail`, `provider`, `model` (strings or null)

## Frontend usage

```ts
import { Channel, invoke } from "@tauri-apps/api/core";

const transcript = new Channel<TranscriptStreamEvent>((msg) => { /* … */ });
await invoke("register_stream_channels", { transcript, hint, cost, status });
await invoke("stream_emit_demo_fixture");
```

Run under **`pnpm tauri dev`** so `Channel` IPC is available.

В MVP-shell экран **Live** регистрирует те же четыре канала при монтировании и может вызвать `stream_emit_demo_fixture` для проверки UI без отдельной вкладки «Стримы».

## Mock transcript engine (Milestone 7)

| Команда | Роль |
|--------|------|
| `mock_transcript_engine_start` | `{ sessionId }` — фоновый поток: partial/final в канал `transcript`, фазы в `status`, опционально строка стоимости в `cost`; строки пишутся в SQLite `transcript_chunk` (upsert по `chunk_id`). |
| `mock_transcript_engine_stop` | Кооперативная остановка между репликами. |

По завершении или отмене в канал статуса уходит `phase: listening`, `detail: mock_engine_idle` (константа `MOCK_ENGINE_IDLE_DETAIL` в `contracts.ts` / Rust `mock_transcript::MOCK_ENGINE_IDLE_DETAIL`). Разрешение: `allow-interviewforge-mock`.

## Deepgram STT (Milestone 8)

| Команда | Роль |
|--------|------|
| `deepgram_stt_start` | `{ sessionId, wasapiLoopback?: boolean }` — фоновый поток + async WebSocket: partial/final в `transcript`, фазы в `status`, upsert в SQLite как у mock. При `wasapiLoopback: true` (только Windows) дополнительный поток пишет в тот же PCM-канал, что и `deepgram_stt_push_pcm` (WASAPI shared loopback → mono 16 kHz PCM16 LE). Не стартует, если уже идёт mock STT. |
| `deepgram_stt_stop` | Остановка: закрытие канала аудио, закрытие сокета, сброс флагов. |
| `deepgram_stt_push_pcm` | `{ pcm: number[] }` — кадры PCM16 little-endian, mono, 16 kHz (до WASAPI источник — только ручной/внешний push). |

По завершении воркера (успех, отмена, исчерпание reconnect): `phase: listening`, `detail: deepgram_session_idle` (`DEEPGRAM_SESSION_IDLE_DETAIL` / `deepgram_stt::DEEPGRAM_SESSION_IDLE_DETAIL`). Разрешение: `allow-interviewforge-deepgram`.

## LiteLLM hint path (Milestone 10)

| Команда | Роль |
|--------|------|
| `llm_run_hint` | `{ sessionId, detectedQuestionId, deepThink }` — blocking HTTP к LiteLLM `/v1/chat/completions`; user-context собирает `context_builder` (профиль, STAR, Q&A, хвост транскрипта — см. `docs/context-builder.md`); шлёт `thinking` / `listening` в `status`, чанки в `hint`, `lineItem` + `sessionTotal` в `cost`; пишет `ai_response` и `cost_event` в SQLite. Требует зарегистрированные каналы стримов и `PromptsRoot` из setup. Разрешение: `allow-interviewforge-llm`. |

## Capability

`allow-interviewforge-streams` in `permissions/interviewforge-streams.toml`, enabled in `capabilities/default.json`.
