# InterviewForge Benchmark Notes

**RC context:** what counts as automated vs manual vs optional before a release candidate is [`release-readiness.md`](release-readiness.md). This file stays the **single place** for **measured** rows and label discipline.

**Weekly loop / metrics pillars:** [`weekly-benchmark-loop.md`](weekly-benchmark-loop.md), [`engineering-metrics.md`](engineering-metrics.md).

## Policy

No public latency, RAM, STT accuracy or cost claim should be treated as **measured** until validated on the target machine and test corpus. Until then, label claims **target** or **pending verification** (see [`docs/copy-sheet.md`](copy-sheet.md)).

**Routing truth (model ids and call paths):** [`docs/llm-routing.md`](llm-routing.md) — keep benchmarks and runbooks aligned with it. **Proxy / local upstream setup:** [`docs/local-models.md`](local-models.md).

## Labels (use consistently)

| Label | Meaning |
|-------|---------|
| **target** | Design goal or placeholder row; no measurement recorded yet. |
| **measured** | You recorded **date**, **method**, **revision**, and **value** on a specific environment; value is reproducible in principle. |
| **pending verification** | Needs a defined procedure, corpus, or successful lane-3 proof (e.g. B02 not yet satisfied). |

**CI (`pnpm verify`) does not produce measured latency or STT accuracy** — it is lane 2 (mock-backed). See [`verification-lanes.md`](verification-lanes.md).

## What can be “measured” today vs still target

| Kind of fact | Typical source | Label when recorded |
|--------------|----------------|---------------------|
| B02 minimum satisfied (settings + proxy + both hint paths in SQLite) | `scripts/runtime-b02-report.ps1` → `b02_minimum_done` | **measured** on that machine/date if `true`; **pending verification** if `false` |
| LiteLLM proxy up; alias responds | `scripts/litellm-health.ps1`, `scripts/litellm-chat.ps1` | **measured** for connectivity only — not app latency |
| Hint first-token latency, RAM, detector precision | Manual method (timestamps, ETW, frozen fixtures) | **target** until you fill a row with method + value |

Do **not** mark latency or RAM as **measured** from automation lane alone.

## Operational loop: record evidence after local validation

After you complete (or retry) lane 3 bring-up:

```powershell
pwsh -File scripts/benchmark-evidence-scaffold.ps1
```

Same via pnpm (repo root):

```bash
pnpm benchmark:evidence
```

The script:

1. Runs `scripts/runtime-b02-report.ps1` (same JSON report as B02).
2. Prints **git HEAD**, **package version**, **resolved settings models** (empty fields mean Rust defaults — see `docs/llm-routing.md`).
3. Emits a **Markdown table row** you can paste into **Results log** below.

**Rules:**

- Use **measured** on the proof row only when `b02_minimum_done` is `true` for that run.
- For latency/RAM/detector rows, keep **target** until you have a real value and method string.
- Never invent numbers — paste only what you observed.

## Initial benchmark areas

| Area | What to measure | Suggested label until done |
|------|------------------|----------------------------|
| Partial transcript onset | Time from audio / mock line to first `partialChunk` | target |
| Hint first-token latency | `hintRunStarted` → first `answerDelta` | target |
| Deep think latency | Same for `deepThink: true` | target |
| Idle RAM | Process private bytes, app at rest | target |
| Active session RAM | Mock or Deepgram + one hint running | target |
| Long session stability | 30+ min, no drift / leaks (qualitative) | pending verification |
| Question detector | Precision/recall on frozen transcript fixtures | pending verification |

## How to capture results (manual)

1. **Build revision:** `git rev-parse --short HEAD` and app version (`package.json` / release tag).
2. **Environment:** OS build, CPU/RAM, network VPN on/off, LiteLLM upstream model id (from proxy admin or response `model` field).
3. **Method:** e.g. screen recording + log timestamps, or DevTools / ETW for RAM (Windows).
4. **Record:** Paste scaffold rows into **Results log** below, or keep a private log and copy summaries here.

## Test inputs needed

- Noisy interview audio
- Russian audio
- English audio
- Mixed behavioral and technical questions
- Filler-heavy transcript cases

Store large assets outside git; reference paths in your log.

## Results log

Add rows below. Remove placeholder instruction rows when you have real entries.

| Date | Metric | Build | Setup | Value | Label |
|------|--------|-------|-------|-------|-------|
| 2026-04-04 | B02 runtime proof (lane 3 minimum) | 5b8d6d8 | Lane 3: local LiteLLM + `pnpm tauri dev`; mock STT -> fast hint -> Deep Think; see `docs/runtime-bringup.md` | true (`b02_minimum_done`) | measured |
| _(instruction)_ | B02 runtime proof | _(git short SHA)_ | lane 3; see `docs/runtime-bringup.md` | `true` / `false` from `b02_minimum_done` | measured **only** if you ran B02 successfully on that date |
| _(instruction)_ | hint first-token p50 | _(git short SHA)_ | mock STT + local LiteLLM; method: _describe_ | _ms — fill in_ | target until filled |

## Automation hooks (not “measured performance”)

- **Compile + unit tests:** `pnpm smoke` (see [`docs/smoke-checks.md`](smoke-checks.md)).
- **CI-parity deterministic gate:** `pnpm verify` (smoke + Promptfoo + mock-backed Playwright). Does not prove real Tauri/LiteLLM/Deepgram — see [`docs/verification-lanes.md`](verification-lanes.md).
- **Rust tests (nextest):** `pnpm test:rust:nextest` — optional parallel runner for the same `src-tauri` tests as `cargo test`.
- **Prompt/output contract (standalone):** `pnpm promptfoo:eval` (see [`docs/promptfoo.md`](promptfoo.md)).
- **Lane 3 proof report:** `pwsh -File scripts/runtime-b02-report.ps1`
- **Benchmark row scaffold:** `pnpm benchmark:evidence`
