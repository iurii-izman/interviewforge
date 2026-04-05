# Sentry

## Purpose

Optional runtime error monitoring for InterviewForge (Rust shell and browser UI). Nothing here is required for local development.

## What the code does today

| Layer | Code | When it activates |
|-------|------|-------------------|
| **Rust / Tauri** | `src-tauri/src/observability.rs` → `init_runtime()` from `src-tauri/src/lib.rs` | `SENTRY_DSN` is non-empty in the **process environment** when the native binary starts. |
| **Browser** | `src/sentry.ts` → `initFrontendSentry()` from `src/index.tsx` | `VITE_SENTRY_DSN` is non-empty in **`import.meta.env`** — Vite injects this from `.env*` and/or the environment **at dev server start / production build** time. Tags `app.layer=frontend`, `runtime.layer=browser` are set after `Sentry.init`. |
| **LLM / Langfuse bridge** | `on_llm_transport_failure` and Langfuse send failures in `observability.rs` | Emits Sentry messages **only if** a Rust Sentry client was initialized (DSN present at startup). |

### Default tags (Rust native)

When `SENTRY_DSN` is set, `init_runtime()` sets:

| Tag | Value |
|-----|--------|
| `app.layer` | `tauri` |
| `runtime.layer` | `rust` |

### LLM transport failure tags (`on_llm_transport_failure`)

Emitted from `src-tauri/src/llm_commands.rs` on LiteLLM errors (after retries). **No** request bodies or keys.

| Tag | Example | Meaning |
|-----|---------|--------|
| `llm.failure_kind` | `timeout`, `circuit_open`, … | Short class from `LlmHttpError::observability_kind()` in `litellm.rs`. |
| `llm.failure_code` | `LITELLM_TIMEOUT` | Stable `LITELLM_*` string from `hint_failure_code` — filter alongside Langfuse success paths. |
| `llm.path_type` | `hint_fast`, `hint_deep` | Which user-facing path failed. |
| `app.session_id` | app session uuid | Same session id Langfuse uses as `sessionId` on successful hint completions. |

If the relevant DSN is missing, the corresponding layer is a no-op. No secrets are read from SQLite.

## Environment variables (all optional)

**Runtime capture**

- `SENTRY_DSN` — Rust/Tauri SDK (native crashes, `capture_message` from observability helpers).
- `VITE_SENTRY_DSN` — `@sentry/browser` (frontend). Must be visible to Vite when you run `pnpm dev` / `pnpm tauri dev` / `pnpm build` (typically `.env.local` or User env).

**CLI / release tooling (not sufficient alone for runtime capture)**

- `SENTRY_AUTH_TOKEN`, `SENTRY_ORG`, `SENTRY_PROJECT` — used for Sentry CLI, source maps, or release automation later. Presence does **not** mean the app is sending events.

Secrets must never be committed.

## Verification (truthful split)

1. **Configuration snapshot (non-blocking)**  
   - `pnpm observability:report` — JSON; see `report_scope` and nested `*_environment` / `frontend_dsn_dotenv_files`.  
   - `pnpm observability:check` (or `just observability-check`) — quick Process/User/Machine listing; does **not** parse `.env*`.

2. **Manual proof (dashboard)**  
   After a controlled error or real session, confirm events in the Sentry project. The report JSON alone does not prove delivery.

3. **What is not automated here**  
   End-to-end proof of frontend capture without `VITE_SENTRY_DSN` set for your dev/build, alert tuning, and sampling — all out of scope for this repo doc.

## Rules

- No DSN or tokens in the repository.
- Local development must work with zero Sentry variables.
- Prefer low noise until real traffic patterns exist; see [`runtime-observability.md`](runtime-observability.md) for how this fits Promptfoo and CI.

## Cursor MCP (optional, separate from runtime)

If you use a **Sentry admin / triage MCP** (org API), it is **local-only** policy and uses credentials such as `SENTRY_AUTH_TOKEN` — not the app `SENTRY_DSN`. See [`mcp-setup.md`](mcp-setup.md) § Sentry MCP and [`mcp-local-recipes.md`](mcp-local-recipes.md) Recipe 9.
