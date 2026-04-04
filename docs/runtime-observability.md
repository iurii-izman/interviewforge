# Runtime Observability Plan

## Langfuse

Use Langfuse in the live LiteLLM path.

Current state:

- active on Rust side via `on_llm_completed`
- fire-and-forget ingestion
- optional in local dev / non-blocking by design

## Sentry

Use Sentry for runtime monitoring once real app flows are mature.

Current state:

- active on Rust side when `SENTRY_DSN` is present
- frontend capture still pending
- environment/release tagging can be expanded later

## Promptfoo

Promptfoo is active now.

- local contract baseline is green
- current role: prompt/output contract regression check
- later expansion: richer eval sets once M12+ output flows stabilize

## Rule

Neither Langfuse nor Sentry should be implemented as Cursor MCP dependencies for this project.

They are runtime systems, not coding-context systems.

## Acceptance / RC usage

- deterministic CI gate:
  - `pnpm promptfoo:eval`
  - `pnpm test:acceptance`
- expanded RC gate:
  - `pnpm promptfoo:eval:full`
  - `pnpm observability:report`

The observability report is non-blocking and configuration-focused by design. Real Langfuse trace inspection still belongs to release-candidate or nightly review after live/practice runs generate actual LLM traffic.
