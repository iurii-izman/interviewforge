# Weekly benchmark and metrics loop

**Audience:** maintainers running a **lightweight** weekly hygiene pass. **Not** required to clone or build the app.

**Schema reference:** [`engineering-metrics.md`](engineering-metrics.md) (quality / speed / cost / reliability).  
**Measured rows:** [`benchmarks.md`](benchmarks.md).  
**Task routing:** [`model-task-scorecard.md`](model-task-scorecard.md).

---

## When to run

- **Weekly** (e.g. Friday) on an active branch, or before a release candidate.  
- On **8 GB RAM** machines, run steps **sequentially** and prefer [`workstation-hardening.md`](workstation-hardening.md).

---

## Loop (≈15–45 min depending on machine)

### 1. Quality (lane 1–2)

```powershell
pnpm smoke
pnpm verify
```

Optional deeper prompt pass (local):

```powershell
pnpm promptfoo:eval:full
```

Record: pass/fail only in your notes unless CI is red — CI history is the archive.

### 2. Reliability snapshot (preflight)

```powershell
pwsh -File scripts/runtime-preflight.ps1
pwsh -File scripts/litellm-health.ps1
```

Expect LiteLLM health to fail if the proxy is off — note “proxy down” vs “unexpected error.”

### 3. Lane 3 proof (if you touched runtime / LLM)

Only when relevant this week:

```powershell
pnpm benchmark:evidence
```

Paste the emitted **markdown row** into [`benchmarks.md`](benchmarks.md) **Results log** when `b02_minimum_done` is `true` or you have a new measured row per policy.

### 4. Observability config (optional, no API keys in repo)

```powershell
pnpm observability:report
```

Confirms env **presence**, not delivery — see [`runtime-observability.md`](runtime-observability.md).

### 5. Langfuse (optional)

If `LANGFUSE_*` is set and you ran real hints: spot-check traces in the UI ([`langfuse.md`](langfuse.md)). No automation required.

### 6. Aggregated snapshot (repo-native)

```powershell
pnpm metrics:weekly
```

Schema **`interviewforge.weekly_metrics.v2`**: includes git head, package version, **`observability_roll_up`** / **`observability_recommended_next_steps`** (from `pnpm observability:report`), and `litellm_health` boolean. Use it as a **repeatable weekly artifact** — paste into tickets or diff week-over-week in a private spreadsheet.

Optional write to local `reports/` (gitignored):

```powershell
pnpm metrics:weekly:save
```

Review the JSON for regressions (e.g. repeated `litellm` health failures or drift to `partially_configured` observability).

### 7. Scorecard reflection (5 min)

Open [`model-task-scorecard.md`](model-task-scorecard.md): for the week’s main work types, confirm **review requirement** and **cost sensitivity** matched how you worked (e.g. prompt edits got Promptfoo + human review).

---

## What not to do

- Do not mark **speed** or **cost** as **measured** in `benchmarks.md` without method + revision ([`benchmarks.md`](benchmarks.md) policy).  
- Do not commit `reports/*.json` unless the team explicitly wants machine snapshots in git (default: gitignored).

---

## Automation reference

| Command | Role in loop |
|---------|----------------|
| `pnpm metrics:weekly` | stdout JSON snapshot |
| `pnpm metrics:weekly:save` | writes `reports/weekly-metrics-*.json` |
| `pnpm benchmark:evidence` | B02 + markdown row for Results log |
| `pnpm observability:report` | env snapshot |
