# Verification lanes (truthful model)

InterviewForge uses **three separate lanes**. They are complementary; none replaces another.

| Lane | Primary commands | What it proves | What it does **not** prove |
|------|------------------|----------------|----------------------------|
| **Compile + unit** | `pnpm smoke` (or `just smoke`) | Production Vite bundle builds; Rust compiles; `src-tauri` unit tests pass (no network in typical config). | Real Tauri IPC, native plugins, SQLite on disk, LiteLLM, Deepgram, Credential Manager. |
| **Automation / mock-backed UI** | `pnpm test:automation` or `pnpm test:acceptance` (same); included in `pnpm verify` | Playwright exercises the Solid UI against `pnpm dev:automation` with `AUTOMATION_MODE=1`. Vite aliases `@tauri-apps/api/*` to `src/testkit/` mocks; backend behavior is simulated in-process. | Real Rust commands, real SQLite, real LiteLLM HTTP, real Deepgram WebSocket, Windows audio paths. |
| **Prompt contracts (deterministic)** | `pnpm promptfoo:eval` (compact echo-only) in `pnpm verify` | Broader echo suites + red-team: `pnpm promptfoo:eval:full` — see [`promptfoo-suites.md`](promptfoo-suites.md). | Provider-backed prompt quality or Langfuse trace proof. |
| **Runtime proof (local / manual)** | `pnpm tauri dev` + steps in [`runtime-bringup.md`](runtime-bringup.md); optional report `pwsh -File scripts/runtime-b02-report.ps1` | End-to-end behavior on your machine: settings, credentials, mock STT through Rust, question detection, hints via LiteLLM when configured. | Nothing in CI without secrets, native stack, and operator time; not a substitute for the automation lane’s speed and determinism. |

## How automation mode is wired

- `playwright.config.ts` starts the dev server with `AUTOMATION_MODE=1`.
- `vite.config.ts` sets `__AUTOMATION_MODE__` and, when that env is set, replaces Tauri API imports with testkit shims.
- In-app, the shell sets `data-automation-mode="1"` on `<html>`; Playwright helpers assert this so tests fail if the wrong server mode is used.

## CI honesty

CI runs the **compile + unit** and **automation / mock-backed** portions of `pnpm verify`. It does **not** run full runtime proof: that requires a Windows desktop, optional API keys, and manual UI steps. Treat green CI as “contracts and mocks are healthy,” not “production runtime is certified.”

Separately, CI runs **Rust dependency policy** checks (`cargo deny`, `cargo audit`) after Clippy — see [`rust-dependency-security.md`](rust-dependency-security.md). That is a supply-chain gate, not a substitute for lane 3 or application pentesting.

## Quick reference

```bash
# Lane 1 — fast local / compile gate
pnpm smoke

# Lane 2 — same as CI’s Playwright step (alias names both work)
pnpm test:automation
pnpm test:acceptance

# Full CI-parity local gate (lane 1 + Promptfoo + lane 2)
pnpm verify

# Lane 3 — real stack (see runtime-bringup.md)
pnpm tauri dev
pwsh -File scripts/runtime-b02-report.ps1

# Rust supply chain (orthogonal to lanes 1–3; also in CI)
pnpm rust:deps

# RC sign-off index + ordered local chain (see release-readiness.md)
pnpm release:rc-signoff
```
