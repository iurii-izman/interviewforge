# Smoke checks (Milestone 17)

Pragmatic validation before manual QA or a release candidate. **Automated** steps run in CI or locally; **manual** steps require `pnpm tauri dev` on Windows with keys as needed.

For the **truthful split** between compile checks, mock-backed Playwright, and real Tauri runtime proof, see [`verification-lanes.md`](verification-lanes.md).

## Automated gates

### Lane 1 — Fast gate (compile + Rust unit tests)

From the repository root:

```bash
pnpm smoke
```

This runs, in order:

1. `pnpm build` — production Vite bundle
2. `cargo check` — Rust library/binary compile
3. `cargo test` — unit tests in `src-tauri` (no network)

Same via Just: `just smoke`.

**Does not prove:** real Tauri window/IPC, on-disk SQLite as used by the app, LiteLLM, Deepgram, or Credential Manager.

### Lane 2 — CI-parity gate (smoke + Promptfoo + automation / mock-backed Playwright)

Matches [`.github/workflows/ci.yml`](../.github/workflows/ci.yml): Rustfmt, Clippy, **`cargo deny`** + **`cargo audit`** (see [`rust-dependency-security.md`](rust-dependency-security.md)), smoke, then **`pnpm prompt:check`**, Promptfoo compact eval, then Playwright against `tests/acceptance` with `AUTOMATION_MODE=1` (Vite + `src/testkit/` mocks, not the Rust backend). Extended echo-only suites run in [`.github/workflows/prompt-eval-extended.yml`](../.github/workflows/prompt-eval-extended.yml) — see [`promptfoo-suites.md`](promptfoo-suites.md).

```bash
pnpm verify
```

Same via Just: `just verify`. Ensures Chromium is installed for Playwright (`playwright install chromium`).

Playwright entry points (equivalent):

- `pnpm test:automation` — preferred name for this lane
- `pnpm test:acceptance` — same command, kept for compatibility

**Does not prove:** real `invoke`/channels to Rust, network calls to LiteLLM or Deepgram, or Windows audio capture. It proves UI + contract behavior against deterministic mocks.

### Rust tests via nextest (optional)

Same tests as `cargo test`, parallel runner (requires [cargo-nextest](https://nexte.st/) installed):

```bash
pnpm test:rust:nextest
```

### Release candidate (RC) gate

**Canonical index:** [`release-readiness.md`](release-readiness.md) — automated vs manual vs optional, `pnpm release:rc-signoff`, bundle report, Obsidian template pointer.

**Narrow deterministic bundle** (full Promptfoo + static prompt layer + observability JSON; does not replace `pnpm verify` or `pnpm rust:deps`):

```bash
pnpm promptfoo:eval:rc
```

Equivalent manual steps: `pnpm promptfoo:eval:full`, `pnpm prompt:check`, `pnpm observability:report` — see [`promptfoo-suites.md`](promptfoo-suites.md).

**One ordered local chain** (Rust deps + `verify` + full Promptfoo + observability report + B02 JSON): `pnpm release:rc-signoff` — see [`release-readiness.md`](release-readiness.md).

Optional quick env listing (Process/User/Machine only): `pnpm observability:check`. The report JSON may also detect `VITE_SENTRY_DSN` in selected `.env*` files and includes **`langfuse.taxonomy`** — see `docs/runtime-observability.md` and [`langfuse.md`](langfuse.md).

Rust dependency policy (local; same tools as CI after Clippy): `pnpm rust:deps` — runs `cargo audit` then `cargo deny`. Policy and interpretation: [`rust-dependency-security.md`](rust-dependency-security.md).

## Manual — critical paths (runtime / real stack)

These steps are **lane 3** (real runtime). They complement, not replace, `pnpm verify`. Check each path once per milestone or before a demo. Mark **N/A** if you skip (e.g. no Deepgram key).

Structured bring-up and B02-style proof: [`runtime-bringup.md`](runtime-bringup.md).

| # | Area | Steps | Expect |
|---|------|--------|--------|
| 1 | **Channels** | Live → app loads, no console IPC errors | Streams register without panic |
| 2 | **Session** | Live → profile + session → «Старт сессии» | Status idle → live; cost line sane |
| 3 | **Mock STT** | Start mock transcript | Partials/finals, SQLite rows, `questionDetected` possible |
| 4 | **Hint (mock)** | With LiteLLM configured → fast hint after question or manual | `hintRunStarted` → deltas → `hintComplete`; cost line item |
| 5 | **Deepgram** | With key → start Deepgram (or loopback on Windows) | `listening` / transcript; stop returns idle detail |
| 6 | **Pause / resume** | Pause STT, resume | Last engine from `localStorage` restarts |
| 7 | **Emergency** | Esc (focus not in input) | STT stops, channels reset |
| 8 | **Practice** | Практика → draft session → typed question → fast hint | Same hint stream contract as Live |
| 9 | **Review** | Разбор → session → notes save → export `.md` | File downloads; markdown has privacy disclaimer |
|10 | **Settings** | Save URL/models; save/clear API keys | Keys in Credential Manager only; banner OK |
|11 | **Knowledge** | База знаний → profile / STAR / cheatsheet CRUD | No SQLite secrets in UI |
| 12 | **Hotkeys** | Ctrl+Shift+S / D / R / H | Match hotkeys in `docs/spec.md` when not typing |

## Compliance copy (quick scan)

- UI and `README` must **not** use wording from **Disallowed** in [`docs/copy-sheet.md`](copy-sheet.md).
- Cost and performance claims in UI: prefer **оценка** / **target**; see [`docs/benchmarks.md`](benchmarks.md).

## Residual risks (short list)

These are accepted for MVP until measured or redesigned:

1. **Latency / cost numbers** in spec and README are **targets**, not benchmarked on your machine until you fill `docs/benchmarks.md` measured rows.
2. **STT / LLM availability** depends on third-party APIs; circuit breaker and retries reduce but do not remove outages.
3. **Question detector** precision/recall is heuristic + optional LLM stage; no guaranteed accuracy metric in-app.
4. **WASAPI loopback** is Windows-specific and sensitive to device/driver quirks; validate on real hardware.
5. **Langfuse / Sentry** are optional env-driven; misconfiguration should not block core flows but reduces observability.
6. **Automation tests** exercise mock-backed Tauri; they are fast and deterministic but **do not** certify the real desktop runtime path (see [`verification-lanes.md`](verification-lanes.md)).
7. **Rust dependency scans** (`cargo deny` / `cargo audit`) reduce supply-chain surprise but **do not** mean “no transitive risk”; see [`rust-dependency-security.md`](rust-dependency-security.md).
8. **Legal / policy** compliance is the user’s responsibility (recording, employer rules); the app states this in UI but does not enforce jurisdiction-specific rules.
