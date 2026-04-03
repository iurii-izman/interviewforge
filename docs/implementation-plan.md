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
