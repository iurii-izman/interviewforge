# Engineering metrics schema (AI station)

**Purpose:** a **lightweight, repo-native** way to talk about quality, speed, cost, and reliability without mandating paid dashboards. This doc defines **pillars** and **signals**; it does not invent numbers.

**Related:** task routing → [`model-task-scorecard.md`](model-task-scorecard.md); measured rows → [`benchmarks.md`](benchmarks.md); weekly ritual → [`weekly-benchmark-loop.md`](weekly-benchmark-loop.md).

---

## Pillars (schema)

| Pillar | Definition (engineering) | Primary repo-native signals | Typical lane |
|--------|---------------------------|----------------------------|--------------|
| **Quality** | Correctness of contracts, parsers, and automated gates | `pnpm verify` (subset), `pnpm promptfoo:eval` / `:full`, Rust tests in `pnpm smoke`, red-team config | 1–2 |
| **Speed** | Latency and responsiveness where users care | Rows in [`benchmarks.md`](benchmarks.md) with honest **target** / **measured** / **pending verification**; optional timestamps in session logs | 3 (manual / instrumented) |
| **Cost** | Token and $ exposure for LLM paths | Langfuse / SQLite cost metadata after real runs ([`langfuse.md`](langfuse.md)); proxy billing from operator | 3 + operator |
| **Reliability** | Failures, recovery, and stability | `pnpm smoke`, B02 report (`scripts/runtime-b02-report.ps1`), Sentry (optional), circuit-breaker behavior in app docs | 2 + 3 |

**Not in schema:** subjective “vibes” scores, mandatory third-party productivity telemetry (e.g. WakaTime).

---

## Mapping: signals → artifacts

| Signal | Where it lives | Blocks release? |
|--------|----------------|------------------|
| Prompt / output contract regression | Promptfoo configs + [`prompt-output-contract.md`](prompt-output-contract.md) | Yes if you change prompts without fixing evals |
| CI parity compile + mock UI | `pnpm verify` | Yes for merge policy (team choice) |
| B02 runtime minimum | `runtime-b02-report.ps1` → `benchmarks.md` | RC / lane 3 sign-off per [`release-readiness.md`](release-readiness.md) |
| Trace / cost visibility | Langfuse (optional env) | No — observability only |
| LiteLLM reachability | `litellm-health.ps1` | Debug / preflight only |
| Weekly operational snapshot | `pnpm metrics:weekly` → JSON schema `interviewforge.weekly_metrics.v2` | No — ritual artifact (`docs/weekly-benchmark-loop.md`) |

### Weekly snapshot (`weekly_metrics.v2`)

[`scripts/weekly-metrics-snapshot.ps1`](../scripts/weekly-metrics-snapshot.ps1) emits:

- `observability_roll_up` — copy of `observability:report` roll-up (`configured` / `partially_configured` / `missing`).
- `observability_recommended_next_steps` — actionable strings from the report script.
- `observability_report` — full nested snapshot (still no secret values).
- `litellm_health`, optional `verify` / `promptfoo_compact` when flags are passed.

Use **`pnpm metrics:weekly:save`** for a dated file under `reports/` (gitignored).

---

## Task / model scorecard link

[`model-task-scorecard.md`](model-task-scorecard.md) maps **work type** → **agent role** and **cost sensitivity**. Use it when choosing:

- how often to run **full** Promptfoo vs compact;
- whether to enable **expensive** model classes for a task;
- when a **human** must review before merge.

The metrics pillars above are **orthogonal**: a change can improve quality (tests green) while speed/cost rows stay **target** until measured.

---

## Optional developer productivity inputs

If individuals track time or focus (manual spreadsheet, optional tools), keep that **outside** the canonical repo. Weekly loop may include a **private** note “hours on lane 3” — not committed as metrics truth.

---

## Changing this schema

If pillars or default signals change, update [`weekly-benchmark-loop.md`](weekly-benchmark-loop.md), [`runtime-observability.md`](runtime-observability.md), and the [`weekly-metrics-snapshot.ps1`](../scripts/weekly-metrics-snapshot.ps1) header / `schema` field in the same PR.
