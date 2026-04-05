# Release readiness (RC sign-off)

**Canonical flow for MVP → release-candidate (RC)** on this repo. It does **not** replace detailed runbooks; it **indexes** them so automated, manual, and optional work stay explicit and non-contradictory.

| Doc | Role |
|-----|------|
| This file | **RC index:** what to run, what it proves, sign-off model |
| [`verification-lanes.md`](verification-lanes.md) | Compile vs automation vs runtime (truthful limits) |
| [`smoke-checks.md`](smoke-checks.md) | Command reference + manual critical-path table |
| [`runtime-bringup.md`](runtime-bringup.md) | Lane 3 (real Tauri + LiteLLM / Deepgram) |
| [`benchmarks.md`](benchmarks.md) | **measured** vs **target** vs **pending verification** |
| [`runtime-observability.md`](runtime-observability.md) | Optional Sentry / Langfuse / Promptfoo roles |

**Not in scope here:** new product features, fake performance claims, or “fully proven runtime” language where only policy or manual checks exist.

---

## One-command local bundle (optional)

From repo root (PowerShell), runs the **automated RC chain** in order and stops on first failure:

```powershell
pnpm release:rc-signoff
```

Equivalent: `just rc-signoff`.

What it runs (see [Automated (local, recommended before RC)](#automated-local-recommended-before-rc)): `rust:deps`, `verify`, `promptfoo:eval:full`, `observability:report`, `runtime-b02-report.ps1`. It does **not** run `pnpm tauri build` by default (slow); use `pnpm release:rc-signoff -- -TauriBuild` if you need a fresh bundle plus [`release:bundle-report`](#build--bundle-artifacts).

---

## Sign-off model

| Category | Meaning |
|----------|---------|
| **Automated green** | Command exited 0; proves exactly what that command’s doc row says—no more. |
| **Manual sign-off** | A human followed a checklist or dashboard; result is not encoded as CI. |
| **Optional / non-blocking** | May be skipped without blocking core RC; telemetry and extended evals fall here. |

**Measured** facts belong in [`benchmarks.md`](benchmarks.md) only with date, method, revision, and environment. **Do not** treat green CI or mock Playwright as measured latency or STT accuracy.

---

## Automated (local, recommended before RC)

| Step | Command | Proves (high level) | Does **not** prove |
|------|---------|---------------------|-------------------|
| Rust supply chain | `pnpm rust:deps` | `cargo audit` + `cargo deny` per policy | App correctness or runtime |
| CI-parity gate | `pnpm verify` | `pnpm smoke` + **`pnpm prompt:check`** + Promptfoo **compact** + mock-backed Playwright | Real Tauri IPC, SQLite on disk, LiteLLM, Deepgram |
| Expanded Promptfoo | `pnpm promptfoo:eval:full` | Wider deterministic suites (see [`promptfoo-suites.md`](promptfoo-suites.md)) | Provider-backed prompt quality |
| Observability snapshot | `pnpm observability:report` | JSON config/taxonomy snapshot | Events delivered to Sentry/Langfuse |
| Lane 3 minimum (machine-local) | `pwsh -File scripts/runtime-b02-report.ps1` | JSON report; `b02_minimum_done` when preconditions met | Same on another machine without re-run |

**PR CI:** [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) — Rustfmt, Clippy, `cargo deny`, `cargo audit`, `pnpm smoke`, **`pnpm prompt:check`**, compact Promptfoo, automation tests. **Provider-free.**

**Extended deterministic (scheduled / manual):** [`.github/workflows/prompt-eval-extended.yml`](../.github/workflows/prompt-eval-extended.yml) — `pnpm prompt:check` + `pnpm promptfoo:eval:full`. Still echo-only; **no** live LLM.

Neither workflow runs `observability:report` or B02 — run those locally for RC (see `pnpm release:rc-signoff`).

**Narrower RC script (deterministic + static layers only):** `pnpm promptfoo:eval:rc` = full Promptfoo + `prompt:check` + `observability:report` (no `rust:deps`, no `verify`, no B02). Prefer **`pnpm release:rc-signoff`** when you want one ordered chain.

---

## Manual sign-off (before calling something an RC)

Use the table in [`smoke-checks.md`](smoke-checks.md) § *Manual — critical paths* for UI flows. Minimum narrative path for “real stack touched” stays in [`runtime-bringup.md`](runtime-bringup.md).

**Human-only (not replaced by scripts):**

- Install/run the **production-style bundle** after `pnpm tauri build` (smoke: app starts, no obvious broken shell).
- Spot-check **copy/compliance** against [`copy-sheet.md`](copy-sheet.md); для публичного RC — согласованность onboarding / пустых состояний с `docs/tasks.md` § R05.
- If you rely on telemetry for this release: confirm **Sentry** and/or **Langfuse** in vendor dashboards after a controlled session ([`sentry.md`](sentry.md), [`langfuse.md`](langfuse.md)); the observability report JSON is **not** delivery proof.

---

## Optional / non-blocking

| Item | Command / pointer |
|------|-------------------|
| Nextest | `pnpm test:rust:nextest` |
| MCP workstation preflight | `pnpm mcp:precheck` — [`mcp-setup.md`](mcp-setup.md) |
| Deepgram local log bundle | `pnpm deepgram:evidence` — [`runtime-bringup.md`](runtime-bringup.md) |
| Benchmark row scaffold (after lane 3) | `pnpm benchmark:evidence` — [`benchmarks.md`](benchmarks.md) |
| Retention presets (truthful limits) | [`retention-presets.md`](retention-presets.md) |
| Weekly metrics snapshot | `pnpm metrics:weekly` — [`weekly-benchmark-loop.md`](weekly-benchmark-loop.md) |
| Langfuse / Sentry | Env-gated; see [`runtime-observability.md`](runtime-observability.md) |

---

## Build / bundle artifacts

After `pnpm tauri build`, summarize installers and binaries under `src-tauri/target/release/bundle/`:

```powershell
pnpm release:bundle-report
```

Emits JSON to stdout (paths, sizes, last write time). Use it as a lightweight **artifact record** for RC notes; it does not codesign or notarize.

---

## Obsidian (non-canonical)

For a short **draft** checklist compatible with the starter vault, use template [`Interviewforge-obsidian/Templates/TPL Release draft.md`](../Interviewforge-obsidian/Templates/TPL%20Release%20draft.md) and point verification bullets at **this** file and [`smoke-checks.md`](smoke-checks.md). Executable truth remains in `docs/` in git.

---

## Residual risks (RC framing)

Same substance as [`smoke-checks.md`](smoke-checks.md) § *Residual risks* and [`benchmarks.md`](benchmarks.md) § *Policy*: API availability, detector heuristics, WASAPI variability, automation vs runtime gap, supply-chain tools vs full security proof, user-side legal/policy responsibility.

---

## Quick copy-paste (minimal manual list)

1. `pnpm release:rc-signoff`
2. `pnpm tauri build` then `pnpm release:bundle-report` (artifact record)
3. Manual rows from [`smoke-checks.md`](smoke-checks.md)
4. Update [`benchmarks.md`](benchmarks.md) if you add **measured** rows; never invent numbers
