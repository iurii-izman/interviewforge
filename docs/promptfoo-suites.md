# Promptfoo eval suites (engineering layout)

**Entry doc:** [`promptfoo.md`](promptfoo.md).  
**Output contract:** [`prompt-output-contract.md`](prompt-output-contract.md).

This document is the **decision map**: what runs where, what blocks CI, and what is report-only.

---

## Suite taxonomy

| Suite | Config / entry | Provider | Role |
|-------|----------------|----------|------|
| **Contracts — compact** | `promptfooconfig.yaml` | `echo` | Minimal hint pipeline + `hint.md` file read; **default CI gate** via `pnpm verify`. |
| **Contracts — expanded** | `promptfooconfig.full.yaml` | `echo` | Extra RU/EN-shaped hint bodies; same contract markers. |
| **Contracts — domains** | `promptfooconfig.domain-*.yaml` | `echo` | Each `prompts/*.md` domain file contains required markers (`pnpm promptfoo:eval:domains` → `scripts/promptfoo-domain-eval.ps1`). |
| **Contracts — classifier** | `promptfooconfig.classifier.yaml` | `echo` | `QUESTION` / `NOT` token shape. |
| **Red-team / adversarial** | `promptfooconfig.redteam.yaml` | `echo` | Deterministic malformed outputs, ordering, injection-style preamble; **no LLM**. |
| **Layer check (non-Promptfoo)** | `scripts/check-prompt-layer.ps1` | — | Static prompt hygiene (`pnpm prompt:check`). |
| **Models / comparison (scaffold)** | [`promptfooconfig.models.scaffold.yaml`](../promptfooconfig.models.scaffold.yaml) | documented | **Not run in CI.** Copy to a **gitignored** `promptfooconfig.*.local.yaml` and add a provider only on your machine. |

---

## Commands vs gates

| Command | Suites included | Blocks CI? |
|---------|-------------------|------------|
| `pnpm promptfoo:eval` | Compact only | **Yes** — part of `pnpm verify`. |
| `pnpm promptfoo:eval:domains` | All `promptfooconfig.domain-*.yaml` | No (unless you add it to CI yourself). |
| `pnpm promptfoo:eval:full` | Expanded + domains + classifier + **red-team** | No by default; use locally and for release-candidate discipline. |
| `pnpm promptfoo:eval:redteam` | Red-team only | No. |
| `pnpm promptfoo:eval:rc` | Full + `prompt:check` + `observability:report` | **No** — produces JSON + checks; does not prove Langfuse delivery. |
| `pnpm prompt:check` | Script | No in CI today; **included in `promptfoo:eval:rc`**. |

**Rule:** Default **`pnpm verify`** stays **provider-free** (echo-only Promptfoo + Playwright install + smoke + automation).

---

## Compact vs full vs release-candidate

- **Compact (`promptfoo:eval`):** fastest signal for “hint contract + file present.” Use in CI.  
- **Full (`promptfoo:eval:full`):** full deterministic regression for prompts and classifier + red-team vectors before merge when touching `prompts/` or parser docs.  
- **Release-candidate (`promptfoo:eval:rc`):** full evals + static prompt layer + **observability config snapshot** (still no live Langfuse API). Pair with manual dashboard checks per [`langfuse.md`](langfuse.md) and [`runtime-observability.md`](runtime-observability.md).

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

1. Add or edit yaml under repo root; domain list must stay in sync with `scripts/promptfoo-domain-eval.ps1`.  
2. If CI scope changes, update this file and [`verification-lanes.md`](verification-lanes.md).  
3. Never add provider secrets.
