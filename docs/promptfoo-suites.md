# Promptfoo eval suites (engineering layout)

**Entry doc:** [`promptfoo.md`](promptfoo.md).  
**Output contract:** [`prompt-output-contract.md`](prompt-output-contract.md).  
**Lanes vs CI:** [`verification-lanes.md`](verification-lanes.md).

This document is the **decision map**: what runs in **PR**, **scheduled/manual extended**, and **RC**, and what is provider-backed **local-only**.

---

## Quality gates (PR vs extended vs RC)

| Gate | Runs in GitHub Actions? | Typical trigger | Commands (repo root) | What it proves |
|------|-------------------------|-----------------|----------------------|----------------|
| **PR / default CI** | Yes — [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) | Every push / PR to `main` | Rustfmt, Clippy, `cargo deny`, `cargo audit`, `pnpm smoke`, `pnpm prompt:check`, `pnpm promptfoo:eval` (compact), `pnpm test:automation` | Compile + unit (smoke), **static** prompt hygiene, **compact** echo-only prompt contract, mock-backed UI automation. **No** live LLM. |
| **Extended deterministic (nightly / manual)** | Yes — [`.github/workflows/prompt-eval-extended.yml`](../.github/workflows/prompt-eval-extended.yml) | Daily schedule + `workflow_dispatch` | `pnpm prompt:check`, `pnpm promptfoo:eval:full` | Full echo suites: expanded + **all** domain markdown configs + classifier + **red-team**; still **no** API keys. |
| **RC (local sign-off)** | No (by design) | Before calling a build an RC | `pnpm release:rc-signoff` (ordered chain) | `rust:deps`, **`pnpm verify`** (includes PR-equivalent prompt steps), **`pnpm promptfoo:eval:full`**, observability JSON snapshot, B02 report script. **Not** a substitute for manual runtime/dashboard checks — see [`release-readiness.md`](release-readiness.md). |
| **RC narrow slice (optional)** | No | Quick deterministic + static + observability JSON | `pnpm promptfoo:eval:rc` | `promptfoo:eval:full` + `prompt:check` + `observability:report` — does **not** run smoke, automation, or `rust:deps`. |

**Mandatory path when you touch the prompt layer**

If you change anything under **`prompts/`**, **`promptfooconfig*.yaml`**, or **`scripts/check-prompt-layer.ps1`** / **`scripts/promptfoo-domain-eval.ps1`** / **`scripts/check-prompt-domain-coverage.ps1`**:

1. Run **`pnpm prompt:check`** (fast static gate).
2. Run **`pnpm promptfoo:eval`** (compact CI parity).
3. Before merge, run **`pnpm promptfoo:eval:full`** (or rely on the **extended** workflow + green PR checks for compact/static/automation).

Opening a PR without at least **(1)** and **(2)** locally is discouraged; CI will enforce them on **`pnpm verify`** / GitHub.

---

## Suite taxonomy

| Suite | Config / entry | Provider | Role |
|-------|----------------|----------|------|
| **Contracts — compact** | `promptfooconfig.yaml` | `echo` | `hint.md` file read + synthetic `[TYPE]` / `[ANSWER]` / `[ADVICE]`; **PR / `pnpm verify`**. |
| **Contracts — expanded** | `promptfooconfig.full.yaml` | `echo` | Extra RU/EN-shaped hint bodies; same contract markers. |
| **Contracts — domains** | `promptfooconfig.domain-*.yaml` | `echo` | One config per `prompts/<name>.md`; **coverage enforced** by `scripts/check-prompt-domain-coverage.ps1` (invoked from `pnpm promptfoo:eval:domains`). |
| **Contracts — classifier** | `promptfooconfig.classifier.yaml` | `echo` | Strict `QUESTION` / `NOT` token shape (javascript + contains). |
| **Red-team / adversarial** | `promptfooconfig.redteam.yaml` | `echo` | Malformed outputs, ordering, injection-style preamble, classifier edge cases; **no LLM**. |
| **Layer check (non-Promptfoo)** | `scripts/check-prompt-layer.ps1` | — | Static prompt hygiene (`pnpm prompt:check`); **PR + extended + `promptfoo:eval:rc`**. |
| **Models / comparison (scaffold)** | [`promptfooconfig.models.scaffold.yaml`](../promptfooconfig.models.scaffold.yaml) | documented | **Not run in CI.** Copy to **gitignored** `promptfooconfig.*.local.yaml` and add a provider only on your machine. |

---

## Commands vs gates

| Command | Suites included | Default CI? | Extended workflow? | In `pnpm verify`? |
|---------|-----------------|-------------|--------------------|-------------------|
| `pnpm prompt:check` | Static `prompts/` | **Yes** | Yes | **Yes** |
| `pnpm promptfoo:eval` | Compact only | **Yes** | No | **Yes** |
| `pnpm promptfoo:domain:coverage` | Filesystem symmetry only | No | No | No |
| `pnpm promptfoo:eval:domains` | All `promptfooconfig.domain-*.yaml` (after coverage check) | No | (inside full) | No |
| `pnpm promptfoo:eval:redteam` | Red-team only | No | (inside full) | No |
| `pnpm promptfoo:eval:full` | Expanded + domains + classifier + red-team | No | **Yes** | No |
| `pnpm promptfoo:eval:rc` | Full + `prompt:check` + `observability:report` | No | No | No |

**Rule:** Default **PR CI** and **`pnpm verify`** stay **provider-free** (echo-only Promptfoo + static prompt check + mock-backed Playwright + smoke).

---

## Compact vs full vs release-candidate

- **Compact (`promptfoo:eval`):** fastest signal for “hint contract + `hint.md` present + section order.”  
- **Full (`promptfoo:eval:full`):** full deterministic regression for prompts, classifier, and red-team vectors.  
- **Extended workflow:** same as full + explicit `prompt:check` step in CI for scheduled/manual signal.  
- **Release-candidate (`pnpm release:rc-signoff` or `pnpm promptfoo:eval:rc`):** see gate table above; observability JSON is **not** Langfuse delivery proof.

---

## Deterministic reproducibility

- All committed Promptfoo configs use **`echo`** (or file reads with echo-shaped vars).  
- Do **not** commit API keys or provider-backed configs.  
- Provider-backed comparisons belong only in **local** yaml (gitignored pattern `promptfooconfig.*.local.yaml`).

---

## Parser fixtures (related, non-Promptfoo)

Structured parse edge cases live under `fixtures/expected/hint-parse/` and TS tests (`parseHintOutput`). Red-team suite **R2** aligns with `missing-advice.txt`; **R4** aligns with leading-content behavior in [`prompt-output-contract.md`](prompt-output-contract.md).

---

## Changing suites

1. Add or edit yaml under repo root; each `prompts/<stem>.md` needs **`promptfooconfig.domain-<stem>.yaml`** (or adjust markdown filename) — `pnpm promptfoo:domain:coverage` / `pnpm promptfoo:eval:domains` will fail if the sets diverge.  
2. If **CI gate** scope changes, update this file, [`.github/workflows/ci.yml`](../.github/workflows/ci.yml), and [`verification-lanes.md`](verification-lanes.md).  
3. If **extended** scope changes, update [`.github/workflows/prompt-eval-extended.yml`](../.github/workflows/prompt-eval-extended.yml).  
4. Never add provider secrets.
