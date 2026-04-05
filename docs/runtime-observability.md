# Runtime observability

How optional monitoring fits next to the rest of the verification model. **Nothing here is on the critical path** for dev or CI.

## Implemented behavior (code, not docs)

| System | Where | Active when | Blocks app? |
|--------|--------|-------------|-------------|
| **Deepgram file log** | `log_deepgram` in `src-tauri/src/deepgram_stt.rs` → `%LOCALAPPDATA%\com.interviewforge.app\logs\deepgram-runtime.log` | Real Tauri run; STT start/stop and worker events | No |
| **Langfuse** | Rust `on_llm_completed` in `src-tauri/src/observability.rs` | All three env vars set (`LANGFUSE_*`) | No — fire-and-forget thread |
| **Sentry (Rust)** | `init_runtime()` in same file, called from `src-tauri/src/lib.rs` | `SENTRY_DSN` set for the native process | No |
| **Sentry (browser)** | `src/sentry.ts`, `initFrontendSentry()` from `src/index.tsx` | `VITE_SENTRY_DSN` baked by Vite into `import.meta.env` | No |
| **Sentry (warnings)** | Langfuse POST failure / LiteLLM transport failure helpers | Rust Sentry client must have been initialized | No |

Frontend Sentry is **implemented**, not “planned.” It is **off** until `VITE_SENTRY_DSN` is provided to Vite (e.g. `.env.local`). A machine with only `SENTRY_DSN` has native capture only — that is expected.

### Coverage matrix (where events originate)

| Signal | Native Rust | Browser | Notes |
|--------|-------------|---------|--------|
| Uncaught panics / native SDK captures | Yes (`SENTRY_DSN`) | — | `app.layer=tauri`, `runtime.layer=rust` default tags. |
| Frontend JS errors | — | Yes (`VITE_SENTRY_DSN`) | `app.layer=frontend`, `runtime.layer=browser` after init (`src/sentry.ts`). |
| LiteLLM transport failure | Yes (`on_llm_transport_failure`) | — | Tags `llm.failure_kind`, `llm.failure_code`, `llm.path_type`, `app.session_id` — see [`sentry.md`](sentry.md). |
| Langfuse HTTP POST failure | Yes (`capture_message` in `observability.rs`) | — | Warning only; does not block hints. |
| LLM success / cost / tokens | — | — | Langfuse ingestion only (`docs/langfuse.md`); not duplicated to Sentry on success. |

## In-app inspect / debug (R03)

On **Live**, an optional checkbox **«Режим диагностики Live»** (`LiveInspectPanel`) shows a compact, local-only snapshot: IPC readiness, session UI state, selected session id, STT engine flags, last question/hint/status/cost line items, LiteLLM base URL and default model ids from settings, and whether Deepgram / LiteLLM proxy **credentials exist** in the OS store (never the secret values). It includes copy actions for session id and a plain-text summary. This is **support-oriented** and does **not** replace full machine reports (`pnpm observability:report`, `runtime-b02-report.ps1`, etc.); see [`release-readiness.md`](release-readiness.md) for RC bundles.

## Promptfoo

- **Role:** deterministic prompt/output contract regression (automation lane). **CI:** `pnpm promptfoo:eval` (compact). **Deeper:** `pnpm promptfoo:eval:full` + [`promptfoo-suites.md`](promptfoo-suites.md).
- **Not a substitute** for Sentry or Langfuse verification.

## MCP rule

**Langfuse** must not become a Cursor MCP dependency — it is **runtime** LLM observability only ([`langfuse.md`](langfuse.md)).

**Sentry (app runtime)** uses `SENTRY_DSN` / `VITE_SENTRY_DSN` in the running app — that is **not** MCP. An optional **Sentry admin / triage MCP** (org API token) is **local-only** policy, documented in [`mcp-setup.md`](mcp-setup.md) § Sentry MCP — it does **not** replace or duplicate runtime capture.

Committed baseline and class policy: [`mcp-setup.md`](mcp-setup.md), [`ai-rules-base.md`](ai-rules-base.md) §9.

## Verification commands (what each proves)

| Command | Proves | Does **not** prove |
|---------|--------|---------------------|
| `pnpm observability:report` | JSON snapshot: env + optional `VITE_SENTRY_DSN` in checked `.env*` files; **`observability_roll_up`** (`configured` / `partially_configured` / `missing` per product); **`recommended_next_steps`**; Langfuse taxonomy reference | Events reached Sentry or Langfuse |
| `pnpm observability:check` | Same vars as before + **human roll-up** (Langfuse / Sentry / overall); still **no** `.env*` parse — use report for Vite | `.env*` contents (use report for Vite DSN hint) |
| `pnpm promptfoo:eval` | Prompt contracts | Runtime telemetry |
| `pnpm test:automation` (alias `pnpm test:acceptance`) | Mock-backed UI | Real LLM → Langfuse path |

**Release candidate:** full sign-off index in [`release-readiness.md`](release-readiness.md). Deterministic slice only: `pnpm promptfoo:eval:rc`. After real LLM traffic, use Sentry and Langfuse **dashboards** per [`langfuse.md`](langfuse.md) / [`sentry.md`](sentry.md); dashboard proof remains manual by design.

## Automation / RC script bundle

- Deterministic CI-style gate (no real telemetry):  
  `pnpm promptfoo:eval`, `pnpm test:automation`
- Expanded local / RC-style gate:  
  `pnpm promptfoo:eval:rc` (includes full Promptfoo + `prompt:check` + `observability:report`)

**Deepgram** is not sent to Sentry/Langfuse by default. Use the local log and [`runtime-bringup.md`](runtime-bringup.md) § *Deepgram runtime diagnostics* (`pnpm deepgram:evidence`).

## OpenTelemetry / standard tracing (future)

Today, traces are **vendor-shaped** (Langfuse HTTP batch + Sentry tags/messages). There is **no** OpenTelemetry exporter in-app.

**Planned direction (contract only in this milestone):**

1. Keep **`obsSchemaVersion`** and stable metadata keys on Langfuse payloads as the cross-tool contract ([`langfuse.md`](langfuse.md)).
2. When adopting OTel, prefer **one** propagation context: reuse `session_id` + `correlation_id` as span attributes (`session.id`, `hint.id` or similar) so dashboards can correlate with SQLite and Langfuse history.
3. Map `path_type` → span name or `if.feature` attribute (`hint_fast`, `hint_deep`, `classifier`).
4. Retain Sentry for error-path signals; OTel would cover latency histograms and distributed traces — not a replacement for user-facing reliability docs.

No OTel crates are required until a milestone explicitly adds them.

## Further reading

- [`sentry.md`](sentry.md) — DSN layers, CLI vars vs runtime, verification split, LLM failure tags.
- [`langfuse.md`](langfuse.md) — ingestion contract and manual trace review.
- [`verification-lanes.md`](verification-lanes.md) — compile vs automation vs real runtime.
