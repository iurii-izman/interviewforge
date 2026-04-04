# Benchmark report — {{title}}

Date: {{date}}  
Label: **target** | **measured** | **pending verification** (definitions: [`docs/benchmarks.md`](../../docs/benchmarks.md))

## Environment

- OS / build:
- Machine (CPU / RAM) — no serials / hostnames if sharing:
- App revision: `git rev-parse --short HEAD`
- LiteLLM / model id (if relevant):
- Lane: automation (2) | real runtime (3)

## Metric under test

| Field | Value |
|-------|--------|
| Metric name | |
| Method | e.g. stopwatch, ETW, script output |
| Setup | mock STT / Deepgram / LiteLLM proxy |

## Result

| Value | Unit | Notes |
|-------|------|--------|
| | | |

## Honest label

- [ ] **measured** — date, method, revision, value recorded on this machine
- [ ] **target** — design goal only
- [ ] **pending verification** — procedure or lane 3 proof still open

## Promotion

Copy a **summary row** into [`docs/benchmarks.md`](../../docs/benchmarks.md) **Results log** when the number is team-ready. Do not claim **measured** in product copy until `benchmarks.md` agrees.

Raw traces / huge logs: keep **outside** git or in `evidence/` (gitignored) per repo policy.

Scaffold: `pnpm benchmark:evidence`
