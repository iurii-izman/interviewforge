# InterviewForge

Windows-first, local-first Tauri 2 desktop app for live interview support, practice and review.

## Status

Current repo release state: **first public alpha** (`0.1.0-1`, label: `alpha.1`).

MVP milestones through **17** are reflected in `docs/tasks.md` (core flows: Live, Practice, Review, settings, reliability, polish). Post-MVP polish through **R05** and **R06** moves the repo from internal RC readiness to a **first public alpha** state: onboarding copy, settings checklist, Live/Practice/Review empty states, `lang="ru"` shell, aligned versioning, and a canonical alpha release note.

Release notes: [`CHANGELOG.md`](CHANGELOG.md).

### Release candidate (RC) readiness

Post-MVP sign-off is **indexed** in [`docs/release-readiness.md`](docs/release-readiness.md): automated commands (`pnpm verify`, `pnpm promptfoo:eval:full`, `pnpm rust:deps`, `pnpm observability:report`, B02 report), manual UI/runtime rows, optional telemetry, and truthful **measured** vs **target** language in [`docs/benchmarks.md`](docs/benchmarks.md).

The release gate that backs this alpha is one ordered local chain: `pnpm release:rc-signoff`. Optional: after `pnpm tauri build`, `pnpm release:bundle-report` (JSON artifact summary).

### Verification (three lanes)

The repo separates **fast compile checks**, **automation tests (mock-backed Tauri / backend)**, and **real runtime proof** (local Tauri + optional LiteLLM / Deepgram). Green Playwright does **not** mean the Rust IPC path or external APIs were exercised. See [`docs/verification-lanes.md`](docs/verification-lanes.md).

Quick compile + Rust unit tests:

```bash
pnpm smoke
```

CI-parity automated gate (smoke + Promptfoo compact + mock-backed Playwright): `pnpm verify` — details in [`docs/smoke-checks.md`](docs/smoke-checks.md). Playwright uses `AUTOMATION_MODE=1` and `src/testkit/` instead of real Tauri APIs.

Manual critical paths and runtime bring-up: [`docs/smoke-checks.md`](docs/smoke-checks.md), [`docs/runtime-bringup.md`](docs/runtime-bringup.md).

Optional observability (Sentry / Langfuse) is env-gated and non-blocking: config snapshot `pnpm observability:report`, quick env listing `pnpm observability:check` — see [`docs/runtime-observability.md`](docs/runtime-observability.md).

**Live inspect (R03):** optional **«Режим диагностики Live»** on the Live screen — compact local snapshot (STT/session/status/hint/cost, settings-derived routing, credential presence without values); copy session id or plain-text summary. Does not replace PowerShell reports in [`docs/release-readiness.md`](docs/release-readiness.md).

**Retention presets (R04):** per-session **local** handling for Review UI + Markdown export (`session.retention_mode` in SQLite); no automatic disk wipe or PII detection — see [`docs/retention-presets.md`](docs/retention-presets.md).

### Где лежат настройки

- Файл: `%AppData%\com.interviewforge.app\settings.json` (несекретные поля).
- Ключи: запись `com.interviewforge.app.credentials` в Credential Manager (учётные записи Windows).

## Core principles

- latency over prose
- short grounded hints over long generic answers
- personal context over model theatrics
- local storage by default
- explicit privacy wording
- no stealth / anti-proctoring functionality

## Stack

- Tauri 2, Rust backend
- Solid.js + TypeScript + Vite
- SQLite, LiteLLM, Deepgram

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable, MSVC toolchain on Windows)
- [Node.js](https://nodejs.org/) LTS
- [pnpm](https://pnpm.io/installation) (version pinned via `packageManager` in `package.json`)

## Development

```bash
pnpm install
pnpm tauri dev
```

Production-style bundle:

```bash
pnpm install
pnpm tauri build
```

The Vite dev server uses port **1420** (see `vite.config.ts`).

## Repository control plane

- [AI rules base](docs/ai-rules-base.md) (canonical agent / governance policy)
- [Agent rules](AGENTS.md) (quick entrypoint)
- [Cursor start prompt](docs/cursor-start-prompt.md)
- [Spec](docs/spec.md)
- [Implementation plan](docs/implementation-plan.md)
- [Tasks](docs/tasks.md)
- [Copy sheet](docs/copy-sheet.md)
- [Benchmarks](docs/benchmarks.md) — measured vs target; `pnpm benchmark:evidence` after lane 3
- [Engineering metrics](docs/engineering-metrics.md) — quality / speed / cost / reliability pillars; [weekly loop](docs/weekly-benchmark-loop.md); `pnpm metrics:weekly`
- [Workstation hardening](docs/workstation-hardening.md) — 8 GB RAM, `src-tauri/.cargo/config.toml`
- [LLM routing](docs/llm-routing.md) — app-side LiteLLM aliases, hint / classifier / deep think paths
- [Local-first models / LiteLLM proxy](docs/local-models.md) — operator runbook, Ollama·OpenRouter options, secrets model; [`config/litellm/`](config/litellm/README.md); health `pnpm litellm:health`, snapshot `pnpm operator:readiness`
- [Verification lanes](docs/verification-lanes.md)
- [Rust dependency security](docs/rust-dependency-security.md) — `pnpm rust:deps` (audit + deny); policy in `src-tauri/deny.toml`
- [Release readiness / RC sign-off](docs/release-readiness.md)
- [Smoke checks](docs/smoke-checks.md)
- [Prompt pack](docs/prompt-pack.md)
- [Promptfoo](docs/promptfoo.md) — [eval suites / CI vs full / RC](docs/promptfoo-suites.md)
- [Langfuse](docs/langfuse.md)
- [Sentry](docs/sentry.md)
- [MCP setup](docs/mcp-setup.md) — baseline vs local classes, extended servers (Filesystem, Memory, SQLite, Obsidian, Sentry admin); [recipes](docs/mcp-local-recipes.md); `pnpm mcp:precheck`, `pnpm mcp:local-sanity`
- [Obsidian vault](docs/obsidian-vault.md) — `Interviewforge-obsidian/` starter + templates; promotion → git is canonical
- [Runtime Observability](docs/runtime-observability.md)

## Constraints

- Keep the MVP structure flat.
- Use typed contracts.
- Prefer Tauri channels for transcript and hint streaming (later milestones).
- Keep secrets out of SQLite, logs and exports.
- Treat performance and accuracy claims as targets until benchmarked.
