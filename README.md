# InterviewForge

Windows-first, local-first Tauri 2 desktop app for live interview support, practice and review.

## Status

MVP milestones through **17** are reflected in `docs/tasks.md` (core flows: Live, Practice, Review, settings, reliability, polish).

### Verification (three lanes)

The repo separates **fast compile checks**, **automation tests (mock-backed Tauri / backend)**, and **real runtime proof** (local Tauri + optional LiteLLM / Deepgram). Green Playwright does **not** mean the Rust IPC path or external APIs were exercised. See [`docs/verification-lanes.md`](docs/verification-lanes.md).

Quick compile + Rust unit tests:

```bash
pnpm smoke
```

CI-parity automated gate (smoke + Promptfoo compact + mock-backed Playwright): `pnpm verify` — details in [`docs/smoke-checks.md`](docs/smoke-checks.md). Playwright uses `AUTOMATION_MODE=1` and `src/testkit/` instead of real Tauri APIs.

Manual critical paths and runtime bring-up: [`docs/smoke-checks.md`](docs/smoke-checks.md), [`docs/runtime-bringup.md`](docs/runtime-bringup.md).

Optional observability (Sentry / Langfuse) is env-gated and non-blocking: config snapshot `pnpm observability:report`, quick env listing `pnpm observability:check` — see [`docs/runtime-observability.md`](docs/runtime-observability.md).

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
- [LLM routing](docs/llm-routing.md) — LiteLLM aliases, hint / classifier / deep think paths
- [Verification lanes](docs/verification-lanes.md)
- [Rust dependency security](docs/rust-dependency-security.md) — `pnpm rust:deps` (audit + deny); policy in `src-tauri/deny.toml`
- [Smoke checks](docs/smoke-checks.md)
- [Prompt pack](docs/prompt-pack.md)
- [Promptfoo](docs/promptfoo.md)
- [Langfuse](docs/langfuse.md)
- [Sentry](docs/sentry.md)
- [MCP Setup](docs/mcp-setup.md)
- [Obsidian Vault](docs/obsidian-vault.md) — committed starter under `Interviewforge-obsidian/`; drafts here, executable truth in `docs/` and `prompts/`
- [Runtime Observability](docs/runtime-observability.md)

## Constraints

- Keep the MVP structure flat.
- Use typed contracts.
- Prefer Tauri channels for transcript and hint streaming (later milestones).
- Keep secrets out of SQLite, logs and exports.
- Treat performance and accuracy claims as targets until benchmarked.
