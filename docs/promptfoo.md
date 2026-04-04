# Promptfoo Integration

## Purpose

Promptfoo is used for **deterministic** prompt and output-contract regression checks. No live LLM provider is required for the default configs.

## Local commands

```powershell
pnpm exec promptfoo --version
pnpm exec promptfoo auth whoami
pnpm promptfoo:eval
pnpm promptfoo:eval:full
pnpm prompt:check
```

## Current scope

| Command | What it checks |
|---------|----------------|
| `pnpm promptfoo:eval` | `prompts/hint.md` present in config; synthetic `[TYPE]` / `[ANSWER]` / `[ADVICE]` shape via echo provider (`promptfooconfig.yaml`). |
| `pnpm promptfoo:eval:domains` | Runs `scripts/promptfoo-domain-eval.ps1`: one small config per markdown under `prompts/` (echo returns file text; asserts markers). |
| `pnpm promptfoo:eval:full` | Contract baselines (`promptfooconfig.full.yaml`) + `promptfoo:eval:domains` + classifier token contract (`promptfooconfig.classifier.yaml`). |
| `pnpm prompt:check` | PowerShell: no `placeholder` wording, minimum length, required substrings (`scripts/check-prompt-layer.ps1`) — includes `hint.md` / `classifier.md` / domains. |

Evals run with cwd = repo root so `prompt_path` file reads resolve correctly.

## Rules

- No secrets in Promptfoo config.
- No provider keys in repo.
- Keep evals versioned alongside prompt contracts (`docs/prompt-output-contract.md`).

## Not covered (honest limits)

- Provider-backed quality or latency comparisons.
- End-to-end proof that production LiteLLM returns valid sections every time — that remains runtime + manual review.
