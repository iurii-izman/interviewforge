# Promptfoo integration

## Purpose

Promptfoo provides **deterministic** prompt and output-contract regression checks. Default and CI paths use the **`echo`** provider only — **no live LLM** and **no API keys** in the repo.

**Suite layout and CI gates:** [`promptfoo-suites.md`](promptfoo-suites.md).

## Commands

```powershell
pnpm exec promptfoo --version
pnpm exec promptfoo auth whoami
pnpm prompt:check
pnpm promptfoo:eval
pnpm promptfoo:domain:coverage
pnpm promptfoo:eval:domains
pnpm promptfoo:eval:redteam
pnpm promptfoo:eval:full
pnpm promptfoo:eval:rc
```

**Gate map (PR / nightly / RC):** [`promptfoo-suites.md`](promptfoo-suites.md) § *Quality gates*.

## Scope (summary)

| Command | What it checks |
|---------|----------------|
| `pnpm prompt:check` | PowerShell static checks on `prompts/` (`scripts/check-prompt-layer.ps1`). **Part of `pnpm verify` and default CI.** |
| `pnpm promptfoo:eval` | **Compact** — `prompts/hint.md` + synthetic `[TYPE]` / `[ANSWER]` / `[ADVICE]` via echo (`promptfooconfig.yaml`). **Used in `pnpm verify`.** |
| `pnpm promptfoo:domain:coverage` | Ensures each `prompts/*.md` has a matching `promptfooconfig.domain-*.yaml` and no orphans (`scripts/check-prompt-domain-coverage.ps1`). |
| `pnpm promptfoo:eval:domains` | Runs every domain yaml after the coverage check (`scripts/promptfoo-domain-eval.ps1`). |
| `pnpm promptfoo:eval:redteam` | Deterministic adversarial vectors — `promptfooconfig.redteam.yaml` (echo + javascript asserts). |
| `pnpm promptfoo:eval:full` | Expanded + domains + classifier + **red-team** (still echo-only). |
| `pnpm promptfoo:eval:rc` | Full + `prompt:check` + `observability:report` JSON — **report-only** for telemetry config; does not call Langfuse API. |

Evals assume **cwd = repo root** so `prompt_path` / `file://` resolve.

## Provider-backed evals (local only)

- Committed configs stay **echo-only**.  
- Optional model comparison: copy [`promptfooconfig.models.scaffold.yaml`](../promptfooconfig.models.scaffold.yaml) to **`promptfooconfig.*.local.yaml`** (gitignored) and add a provider per Promptfoo docs.  
- Never commit keys or `*.local.yaml`.

## Rules

- No secrets in Promptfoo config.  
- Do not make **provider** evals part of default `pnpm verify`.  
- Keep evals aligned with [`prompt-output-contract.md`](prompt-output-contract.md).

## Not covered

- Provider quality, latency, or cost **comparisons** in CI.  
- Proof that production LiteLLM always returns valid sections — **runtime** + manual review ([`verification-lanes.md`](verification-lanes.md)).
