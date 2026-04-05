# InterviewForge — Claude Code (secondary agent)

Use this file as the **onboarding pointer** when Claude Code (or another non-Cursor agent) works in this repository. It does **not** replace canonical product and governance rules.

## Read first (order)

1. [`docs/ai-rules-base.md`](docs/ai-rules-base.md) — **canonical** boundaries, stack, verification, MCP summary, delivery.
2. [`docs/agent-delegation-policy.md`](docs/agent-delegation-policy.md) — **process**: primary vs secondary, escalation, what needs human approval, no-autopilot tasks.
3. [`docs/model-task-scorecard.md`](docs/model-task-scorecard.md) — **routing**: task type → agent role → model class → review bar.

Then skim [`AGENTS.md`](AGENTS.md) for command shortcuts and doc index.

## Default role here

Unless the human explicitly assigns primary implementation to this session, treat **this agent as secondary**: review, validation, architecture notes, security review, git hygiene suggestions, doc consistency checks, and prompt/eval alignment — not unilateral large feature work on `main`.

If you **are** primary for a task, follow the same canonical rules as any implementer; still run the verification commands in `AGENTS.md` after substantive edits.

## Hard constraints (summary)

- No stealth, anti-proctoring, invisible overlays, or anti-screen-share behavior or copy.
- No benchmark or latency claims without rows in [`docs/benchmarks.md`](docs/benchmarks.md).
- Windows-first Tauri 2 app; do not assume Linux CI covers Windows audio/credentials/packaging.

## Where product truth lives

- Spec: [`docs/spec.md`](docs/spec.md)
- Tasks / milestones: [`docs/tasks.md`](docs/tasks.md)
- Prompt eval layout: [`docs/promptfoo-suites.md`](docs/promptfoo-suites.md); Langfuse taxonomy: [`docs/langfuse.md`](docs/langfuse.md)
- Obsidian vault (drafts only): [`docs/obsidian-vault.md`](docs/obsidian-vault.md) — promote to `docs/` / `prompts/` before treating as canonical
- App LLM routing vs LiteLLM operator setup: [`docs/llm-routing.md`](docs/llm-routing.md), [`docs/local-models.md`](docs/local-models.md)
- Metrics / weekly loop: [`docs/engineering-metrics.md`](docs/engineering-metrics.md), [`docs/weekly-benchmark-loop.md`](docs/weekly-benchmark-loop.md); low-RAM dev: [`docs/workstation-hardening.md`](docs/workstation-hardening.md)
- Editor-enforced snippets: [`.cursor/rules/`](.cursor/rules/) — stay aligned with `docs/ai-rules-base.md` when you touch matching paths.

## MCP and secrets

Committed MCP baseline: [`.cursor/mcp.json`](.cursor/mcp.json) (four servers, no `env`). **Extended** workstation MCP (Filesystem, Memory, SQLite, Obsidian, Sentry admin) is **local-only** by policy — [`docs/mcp-setup.md`](docs/mcp-setup.md). Recipes: [`docs/mcp-local-recipes.md`](docs/mcp-local-recipes.md). Templates: [`.cursor/mcp.local.example.json`](.cursor/mcp.local.example.json), [`.cursor/mcp.local.extended.example.json`](.cursor/mcp.local.extended.example.json). Precheck: `pnpm mcp:precheck`; optional local id listing: `pnpm mcp:local-report`; placeholder scan: `pnpm mcp:local-sanity`. LiteLLM operator: [`docs/local-models.md`](docs/local-models.md), `pnpm litellm:health`, `pnpm operator:readiness`. Rust advisory inventory: [`docs/rust-dependency-risk-register.md`](docs/rust-dependency-risk-register.md). Never commit tokens, PATs, or OAuth material.
