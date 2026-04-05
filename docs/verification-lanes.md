# Verification lanes (truthful model)

InterviewForge uses **four complementary lanes** (plus an explicit **quality-gate** story for CI). None replaces another.

**Where PR vs nightly vs RC run:** [`promptfoo-suites.md`](promptfoo-suites.md) § *Quality gates* and [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) / [`.github/workflows/prompt-eval-extended.yml`](../.github/workflows/prompt-eval-extended.yml).

| Lane | Primary commands | What it proves | What it does **not** prove |
|------|------------------|----------------|----------------------------|
| **Compile + unit** | `pnpm smoke` (or `just smoke`) | Production Vite bundle builds; Rust compiles; `src-tauri` unit tests pass (no network in typical config). | Real Tauri IPC, native plugins, SQLite on disk, LiteLLM, Deepgram, Credential Manager. |
| **Automation / mock-backed UI** | `pnpm test:automation` or `pnpm test:acceptance` (same); included in `pnpm verify` | Playwright exercises the Solid UI against `pnpm dev:automation` with `AUTOMATION_MODE=1`. Vite aliases `@tauri-apps/api/*` to `src/testkit/` mocks; backend behavior is simulated in-process. | Real Rust commands, real SQLite, real LiteLLM HTTP, real Deepgram WebSocket, Windows audio paths. |
| **Prompt contracts (deterministic)** | **PR / `pnpm verify`:** `pnpm prompt:check` + `pnpm promptfoo:eval` (compact). **Extended:** `pnpm promptfoo:eval:full` — see [`promptfoo-suites.md`](promptfoo-suites.md). | Static prompt hygiene; echo-only contract regression (compact on every PR; full suite on extended workflow / before merge when touching prompts). | Provider-backed prompt quality or Langfuse trace proof. |
| **Runtime proof (local / manual)** | `pnpm tauri dev` + steps in [`runtime-bringup.md`](runtime-bringup.md); optional report `pwsh -File scripts/runtime-b02-report.ps1` | End-to-end behavior on your machine: settings, credentials, mock STT through Rust, question detection, hints via LiteLLM when configured. | Nothing in CI without secrets, native stack, and operator time; not a substitute for the automation lane’s speed and determinism. |

## How automation mode is wired

- `playwright.config.ts` starts the dev server with `AUTOMATION_MODE=1`.
- `vite.config.ts` sets `__AUTOMATION_MODE__` and, when that env is set, replaces Tauri API imports with testkit shims.
- In-app, the shell sets `data-automation-mode="1"` on `<html>`; Playwright helpers assert this so tests fail if the wrong server mode is used.

## CI honesty

**Default PR CI** ([`ci.yml`](../.github/workflows/ci.yml)) runs the same **prompt static + compact Promptfoo** steps as `pnpm verify`, plus Rustfmt, Clippy, `cargo deny`, `cargo audit`, smoke, and mock-backed Playwright. It does **not** run `pnpm promptfoo:eval:full` (that is the [**prompt-eval-extended**](../.github/workflows/prompt-eval-extended.yml) workflow on a schedule / manual dispatch).

CI does **not** run full **runtime proof** (lane 4): that requires a Windows desktop, optional API keys, and manual UI steps. Treat green PR CI as “contracts and mocks are healthy,” not “production runtime is certified.”

Separately, CI runs **Rust dependency policy** checks (`cargo deny`, `cargo audit`) after Clippy — see [`rust-dependency-security.md`](rust-dependency-security.md). That is a supply-chain gate, not a substitute for runtime lanes or application pentesting.

## Quick reference

```bash
# Lane 1 — fast local / compile gate
pnpm smoke

# Lane 2 — same as CI’s Playwright step (alias names both work)
pnpm test:automation
pnpm test:acceptance

# Full default CI-parity local gate (lane 1 + prompt static + compact Promptfoo + lane 2)
pnpm verify

# Lane 4 — real stack (see runtime-bringup.md)
pnpm tauri dev
pwsh -File scripts/runtime-b02-report.ps1

# Extended deterministic Promptfoo (also workflow prompt-eval-extended.yml)
pnpm promptfoo:eval:full

# Rust supply chain (orthogonal to app lanes; also in CI)
pnpm rust:deps

# RC sign-off index + ordered local chain (see release-readiness.md)
pnpm release:rc-signoff
```
