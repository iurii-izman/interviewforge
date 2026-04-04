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

## Promptfoo

- **Role:** deterministic prompt/output contract regression (automation lane).
- **Not a substitute** for Sentry or Langfuse verification.

## MCP rule

Neither Langfuse nor Sentry should be implemented as Cursor MCP dependencies for this project. They are runtime systems, not coding-context systems. Committed MCP baseline and exclusions: [`mcp-setup.md`](mcp-setup.md), [`ai-rules-base.md`](ai-rules-base.md) §9.

## Verification commands (what each proves)

| Command | Proves | Does **not** prove |
|---------|--------|---------------------|
| `pnpm observability:report` | JSON snapshot: env + optional `VITE_SENTRY_DSN` in checked `.env*` files (see `report_scope` in output) | Events reached Sentry or Langfuse |
| `pnpm observability:check` | Which vars exist on Process/User/Machine | `.env*` contents (use report for Vite DSN hint) |
| `pnpm promptfoo:eval` | Prompt contracts | Runtime telemetry |
| `pnpm test:automation` (alias `pnpm test:acceptance`) | Mock-backed UI | Real LLM → Langfuse path |

**Release-candidate / nightly:** after real LLM traffic, use Sentry and Langfuse **dashboards** (or a deliberate test error) to confirm delivery. That step is manual by design.

## Automation / RC script bundle

- Deterministic CI-style gate (no real telemetry):  
  `pnpm promptfoo:eval`, `pnpm test:automation`
- Expanded local gate often paired with observability config:  
  `pnpm promptfoo:eval:full`, `pnpm observability:report`

**Deepgram** is not sent to Sentry/Langfuse by default. Use the local log and [`runtime-bringup.md`](runtime-bringup.md) § *Deepgram runtime diagnostics* (`pnpm deepgram:evidence`).

## Further reading

- [`sentry.md`](sentry.md) — DSN layers, CLI vars vs runtime, verification split.
- [`langfuse.md`](langfuse.md) — ingestion contract and manual trace review.
- [`verification-lanes.md`](verification-lanes.md) — compile vs automation vs real runtime.
