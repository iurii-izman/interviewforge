# Smoke checks (Milestone 17)

Pragmatic validation before manual QA or a release candidate. **Automated** steps run in CI or locally; **manual** steps require `pnpm tauri dev` on Windows with keys as needed.

## Automated gate

From the repository root:

```bash
pnpm smoke
```

This runs, in order:

1. `pnpm build` — production Vite bundle
2. `cargo check` — Rust library/binary compile
3. `cargo test` — unit tests in `src-tauri` (no network)
4. deterministic acceptance subset: `pnpm test:acceptance`
5. compact prompt contract gate: `pnpm promptfoo:eval`

Expanded RC gate:

```bash
pnpm promptfoo:eval:full
pnpm observability:report
```

## Manual — critical paths

Check each path once per milestone or before a demo. Mark **N/A** if you skip (e.g. no Deepgram key).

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
|12 | **Hotkeys** | Ctrl+Shift+S / D / R / H | Match `docs/spec.md` § hotkeys when not typing |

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
6. **Legal / policy** compliance is the user’s responsibility (recording, employer rules); the app states this in UI but does not enforce jurisdiction-specific rules.
