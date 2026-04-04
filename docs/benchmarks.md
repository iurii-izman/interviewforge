# InterviewForge Benchmark Notes

## Policy

No public latency, RAM, STT accuracy or cost claim should be treated as **measured** until validated on the target machine and test corpus. Until then, label claims **target** or **pending verification** (see [`docs/copy-sheet.md`](copy-sheet.md)).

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

## How to capture results (helper)

1. **Build revision:** `git rev-parse --short HEAD` and app version (`Cargo.toml` / `package.json`).
2. **Environment:** OS build, CPU/RAM, network VPN on/off, LiteLLM upstream model id.
3. **Method:** e.g. screen recording + log timestamps, or DevTools / ETW for RAM (Windows).
4. **Record:** Add a row under **Results log** below, or attach a separate file under `docs/` if needed.

## Test inputs needed

- Noisy interview audio
- Russian audio
- English audio
- Mixed behavioral and technical questions
- Filler-heavy transcript cases

Store large assets outside git; reference paths in your log.

## Results log (template)

| Date | Metric | Build | Setup | Value | Label |
|------|--------|-------|-------|-------|-------|
| _pending_ | hint first-token p50 | | mock STT + local LiteLLM | | measured / target |

## Automation hooks

- **Compile + unit tests:** `pnpm smoke` (see [`docs/smoke-checks.md`](smoke-checks.md)).
- **Prompt/output contract:** `pnpm promptfoo:eval` (see [`docs/promptfoo.md`](promptfoo.md)).

## Labels

- **target** — design goal, not yet measured on reference hardware.
- **measured** — recorded with method and revision.
- **pending verification** — needs a defined procedure or corpus.
