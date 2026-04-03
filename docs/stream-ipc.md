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

- **Transcript:** `partialChunk`, `finalChunk`, `cleared`
- **Hint:** `answerDelta`, `adviceDelta`, `segmentComplete`, `hintComplete`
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

## Capability

`allow-interviewforge-streams` in `permissions/interviewforge-streams.toml`, enabled in `capabilities/default.json`.
