# Promptfoo Integration

## Purpose

Promptfoo is used in InterviewForge for prompt and output-contract regression checks.

At the current stage it validates:

- output shape for live hints
- section contract for `[TYPE]`, `[ANSWER]`, `[ADVICE]`
- basic prompt regression behavior without requiring a live provider

## Local commands

```powershell
pnpm exec promptfoo --version
pnpm exec promptfoo auth whoami
pnpm exec promptfoo eval -c promptfooconfig.yaml
```

## Current scope

- primary file under evaluation: `prompts/hint.md`
- local baseline provider: `echo`
- contract-focused assertions only

## Planned expansion

After parser work and LiteLLM integration:

- add malformed-output cases
- add parser golden tests
- add domain-prompt eval suites
- add provider-backed comparisons

## Rules

- no secrets in Promptfoo config
- no provider keys in repo
- keep evals versioned alongside prompt contracts

