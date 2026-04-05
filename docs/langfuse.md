# Langfuse

## Purpose

Optional LLM observability for the **real Rust / LiteLLM path**: one **trace** + one **generation** per completed call, keyed by app session and path metadata. **Non-blocking**; missing env skips ingestion.

## What the code does today

- **Location:** `src-tauri/src/observability.rs`  
- **Hook:** `on_llm_completed` after token/cost are known (after SQLite `ai_response` path in `llm_commands.rs` / classifier in `question_detector.rs`).  
- **Transport:** fire-and-forget HTTP `POST` to `{LANGFUSE_BASE_URL}/api/public/ingestion` with a **batch** of two events.  
- **Auth:** `LANGFUSE_PUBLIC_KEY` + `LANGFUSE_SECRET_KEY` (HTTP Basic), read only from environment — never from SQLite or logs.  
- **Failures:** optional Sentry **warning** if Rust Sentry initialized; never blocks hint/classifier flows.

## Environment variables (optional)

- `LANGFUSE_PUBLIC_KEY`  
- `LANGFUSE_SECRET_KEY`  
- `LANGFUSE_BASE_URL` (trailing slash trimmed in code)

If any of the three is missing, ingestion is skipped with no user-visible error.

Secrets must never be committed.

---

## Trace taxonomy (implemented contract)

All names below match **`observability.rs`** JSON today. Langfuse UI may normalize display; filter using these fields.

### Batch structure

| Ingestion step | `type` | Purpose |
|----------------|--------|---------|
| 1 | `trace-create` | Session-scoped trace root. |
| 2 | `generation-create` | Token usage + cost on that trace. |

### Trace (`trace-create` body)

| Field | Source | Notes |
|-------|--------|-------|
| `id` | Random UUID per send | New trace each completion (not reused across calls). |
| `timestamp` | RFC3339 UTC | Same wall time as paired generation. |
| `name` | `path_type` | **Feature / path typing** — see enum below. |
| `sessionId` | App session id string | **Session grouping** in Langfuse UI. |
| `environment` | `development` or `production` | From Rust `debug_assertions`. |
| `metadata.provider` | LiteLLM provider label | e.g. litellm-backed string from app. |
| `metadata.model` | Model id reported for the call | **Model attribution**. |
| `metadata.pathType` | Same as `name` | Redundant stable key for filters. |
| `metadata.detectedQuestionId` | SQLite id or null | **Question linkage**; `null` when absent. |
| `metadata.correlationId` | Hint / `ai_response` id or null | Ties trace to app rows; classifier often `null`. |
| `metadata.outcome` | Always `success` on this path | Failures are not ingested here (see Sentry `on_llm_transport_failure`). |
| `metadata.obsSchemaVersion` | Integer | `1` today — bump when payload shape changes. |
| `metadata.appRelease` | `CARGO_PKG_VERSION` | Correlates with Sentry `release` on native builds. |
| `metadata.runtimeLayer` | `rust` | Distinguishes from future browser-side spans. |

### Generation (`generation-create` body)

| Field | Source | Notes |
|-------|--------|-------|
| `id` | Random UUID | Generation row id. |
| `traceId` | Same as trace `id` above | Links generation to trace. |
| `name` | `path_type` | Matches trace name. |
| `model` | Model id | Duplicates metadata for Langfuse dashboards. |
| `environment` | `development` / `production` | Same as trace. |
| `usage.promptTokens` | From LiteLLM | Integer. |
| `usage.completionTokens` | From LiteLLM | Integer. |
| `usage.totalTokens` | Sum | `prompt + completion` (saturating). |
| `costDetails.total` | `estimated_cost_usd` | **Cost attribution** (USD). |
| `metadata.provider` | Provider string | |
| `metadata.model` | Same as top-level `model` | Duplicated for Langfuse filter UX. |
| `metadata.pathType` | `path_type` | |
| `metadata.detectedQuestionId` | Option | Same as trace metadata. |
| `metadata.correlationId` | Option | Same as trace. |
| `metadata.outcome` | `success` | |
| `metadata.obsSchemaVersion` | `1` | |
| `metadata.appRelease` | Crate version | |
| `metadata.runtimeLayer` | `rust` | |
| `metadata.promptTokens` / `completionTokens` / `totalTokens` | Integers | Mirror top-level `usage` for metadata-only dashboards. |
| `metadata.estimatedCostUsd` | Float | Mirror `costDetails.total`. |

### `path_type` enum (stable strings)

Emitted only from Rust call sites:

| Value | Emitted when |
|-------|----------------|
| `hint_fast` | Hint completion, `deep_think == false` (`llm_commands.rs`). |
| `hint_deep` | Hint completion, `deep_think == true`. |
| `classifier` | Stage C classifier LLM completion (`question_detector.rs`). |

There is **no** separate span per retry internally; one batch per successful `on_llm_completed`.

---

## Dashboard discipline

1. **Filter by `sessionId`** — matches app session (use app UI or logs to copy id when debugging).  
2. **Filter by trace/generation `name` / `metadata.pathType`** — `hint_fast`, `hint_deep`, `classifier`.  
3. **Environment** — separate dev noise from release builds.  
4. **Cost** — use `costDetails.total` + usage columns; treat as **estimated** unless finance says otherwise.

**Not sent:** raw prompts, full completion text, API keys, user transcript text (ingestion is metadata + usage only in current implementation).

---

## Verification (truthful split)

1. **Configuration snapshot (repo-safe)**  
   `pnpm observability:report` — see `langfuse.*`, `langfuse.taxonomy`, and `observability_roll_up`. Confirms env presence, **not** HTTP success.

2. **Manual proof (dashboard)**  
   Run a real hint under `pnpm tauri dev` with all `LANGFUSE_*` set; open Langfuse and find traces by `sessionId` / `path_type`. Optional: `pnpm observability:report -SessionId "<id>" -WriteReport` for a dated JSON artifact (reminder string only).

3. **Not automated here**  
   Trace quality scoring, prompt diff workflows, CI calls to Langfuse API — out of scope; mock Playwright does not exercise this path.

---

## Release-candidate / nightly runbook

Use after a build candidate touches LLM paths or observability code.

1. **Machine:** set `LANGFUSE_PUBLIC_KEY`, `LANGFUSE_SECRET_KEY`, `LANGFUSE_BASE_URL` (User or Process env).  
2. **Repo checks:** `pnpm promptfoo:eval:rc` (deterministic evals + config JSON).  
3. **Runtime:** `pnpm tauri dev` — run at least one **fast** hint and, if applicable, one **classifier** path and optionally **deep think**.  
4. **Dashboard:** confirm new traces; spot-check `hint_fast` / `classifier` names, token totals, and session id.  
5. **Failure mode:** if ingestion fails and Sentry Rust is on, look for warning `Langfuse ingestion failed: ...`; fix network or keys — app should still function.

## Rules

- No secrets in repo.  
- Integration remains optional for local development.  
- Observability must not block core app behavior.  
- **Cursor MCP:** Langfuse is **runtime-only** — not a committed MCP server ([`mcp-setup.md`](mcp-setup.md)).

## Related

- [`runtime-observability.md`](runtime-observability.md) — lane split vs Promptfoo / Sentry.  
- [`verification-lanes.md`](verification-lanes.md) — what CI proves.  
- [`llm-routing.md`](llm-routing.md) — app alias strings sent to LiteLLM (metadata `model` reflects gateway-reported id).  
- [`local-models.md`](local-models.md) — operator-side proxy mapping (does not change ingestion shape).
