# Langfuse

## Purpose

Optional LLM observability for the **real Rust / LiteLLM path**: traces and generations keyed by session and path metadata. Optional and non-blocking.

## What the code does today

- **Location:** `src-tauri/src/observability.rs`
- **Hook:** `on_llm_completed` runs after token/cost are known (same timing as SQLite persistence intent in comments).
- **Transport:** fire-and-forget HTTP `POST` to `{LANGFUSE_BASE_URL}/api/public/ingestion` (batch: trace-create + generation-create).
- **Auth:** `LANGFUSE_PUBLIC_KEY` + `LANGFUSE_SECRET_KEY` (Basic), read only from environment — never from SQLite or logs.
- **Failures:** logged to Sentry as a warning **only if** Rust Sentry was initialized; Langfuse errors never block hint/classifier/deep-think flows.

## Environment variables (optional)

- `LANGFUSE_PUBLIC_KEY`
- `LANGFUSE_SECRET_KEY`
- `LANGFUSE_BASE_URL` (no trailing slash required; code trims)

If any of the three is missing, ingestion is skipped with no error surface to the user.

Secrets must never be committed.

## Verification (truthful split)

1. **Configuration snapshot**  
   `pnpm observability:report` — see `langfuse.*_environment` and `status`. Confirms keys exist in Process/User/Machine for this machine context, not that Langfuse accepted payloads.

2. **Manual proof (dashboard)**  
   Run a real hint under `pnpm tauri dev` with LiteLLM + Langfuse env set, then open the Langfuse UI and inspect traces (optionally filter by `sessionId` from the app). Use `-SessionId` on the report script only as a reminder string in JSON — **the script does not call Langfuse APIs**.

3. **Not covered**  
   Automated trace quality checks, prompt diff workflows, and CI verification of Langfuse — out of scope; mock-backed Playwright does not exercise this path.

## Rules

- No secrets in repo.
- Integration must remain optional for local development.
- Observability must not block core app behavior.
