# InterviewForge

Windows-first, local-first Tauri 2 desktop app for live interview support, practice and review.

## Status

Milestones 1–8 are already partially or fully in place:

- Tauri 2 + Solid + TypeScript + pnpm scaffold
- settings UI and Windows credential storage
- SQLite schema and repository layer
- typed IPC/data DTO contracts
- streaming foundation with Tauri channels
- prompt loading and hint parser contract
- mock transcript engine
- Deepgram streaming foundation

Current source of truth for progress: `docs/tasks.md`.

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
- SQLite, LiteLLM, Deepgram (later milestones)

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

- [Spec](docs/spec.md)
- [Implementation plan](docs/implementation-plan.md)
- [Tasks](docs/tasks.md)
- [Copy sheet](docs/copy-sheet.md)
- [Benchmarks](docs/benchmarks.md)
- [Promptfoo](docs/promptfoo.md)
- [Langfuse](docs/langfuse.md)
- [Sentry](docs/sentry.md)
- [MCP Setup](docs/mcp-setup.md)
- [Obsidian Vault](docs/obsidian-vault.md)
- [Runtime Observability](docs/runtime-observability.md)
- [Agent rules](AGENTS.md)

## Constraints

- Keep the MVP structure flat.
- Use typed contracts.
- Prefer Tauri channels for transcript and hint streaming (later milestones).
- Keep secrets out of SQLite, logs and exports.
- Treat performance and accuracy claims as targets until benchmarked.
