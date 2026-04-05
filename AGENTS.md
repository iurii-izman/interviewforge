# InterviewForge Agent Rules

**Canonical policy:** [`docs/ai-rules-base.md`](docs/ai-rules-base.md) — read it for full rules; this file is the **quick entrypoint**.

## Mission (summary)

Windows-first, local-first **Tauri 2** app: live interview support, practice, and review. **Not** stealth, **not** anti-proctoring, **not** autonomous answers. Conservative privacy wording.

## Where to look

| Need | Doc / path |
|------|------------|
| Full agent + governance rules | [`docs/ai-rules-base.md`](docs/ai-rules-base.md) |
| Multi-agent delegation (primary/secondary, escalation) | [`docs/agent-delegation-policy.md`](docs/agent-delegation-policy.md) |
| Task / model routing (scorecard) | [`docs/model-task-scorecard.md`](docs/model-task-scorecard.md) |
| Claude Code / secondary agent pointer | [`CLAUDE.md`](CLAUDE.md) |
| Cursor first-turn prompt | [`docs/cursor-start-prompt.md`](docs/cursor-start-prompt.md) |
| MCP workstation (classes, baseline vs local, extended servers, recipes) | [`docs/mcp-setup.md`](docs/mcp-setup.md), [`docs/mcp-local-recipes.md`](docs/mcp-local-recipes.md) |
| Editor rules by file type | [`.cursor/rules/`](.cursor/rules/) |
| Product spec | [`docs/spec.md`](docs/spec.md) |
| Milestones | [`docs/tasks.md`](docs/tasks.md) |
| Release candidate (RC) sign-off | [`docs/release-readiness.md`](docs/release-readiness.md) |
| Live inspect / debug (R03) | [`docs/runtime-observability.md`](docs/runtime-observability.md) § In-app inspect / debug |
| Retention presets (R04) | [`docs/retention-presets.md`](docs/retention-presets.md) |
| LLM routing (app aliases / paths) | [`docs/llm-routing.md`](docs/llm-routing.md) |
| LiteLLM proxy / local-first / optional Ollama·OpenRouter | [`docs/local-models.md`](docs/local-models.md), [`config/litellm/README.md`](config/litellm/README.md) |
| Benchmarks + measured discipline | [`docs/benchmarks.md`](docs/benchmarks.md), `pnpm benchmark:evidence` after lane 3 |
| Rust dependency / security governance | [`docs/rust-dependency-security.md`](docs/rust-dependency-security.md), [`docs/rust-dependency-risk-register.md`](docs/rust-dependency-risk-register.md), `pnpm rust:deps` |
| Draft / process vault (templates, promotion matrix; git = truth) | [`Interviewforge-obsidian/`](Interviewforge-obsidian/README.md), [`docs/obsidian-vault.md`](docs/obsidian-vault.md) |
| Engineering metrics pillars + weekly loop | [`docs/engineering-metrics.md`](docs/engineering-metrics.md), [`docs/weekly-benchmark-loop.md`](docs/weekly-benchmark-loop.md) |
| Low-RAM Windows / Cargo jobs | [`docs/workstation-hardening.md`](docs/workstation-hardening.md), `src-tauri/.cargo/config.toml` |

## Verification (short)

- **`pnpm smoke`** — compile + Rust unit tests (not real Tauri/runtime).  
- **`pnpm test:automation`** (= `pnpm test:acceptance`) — mock-backed Playwright.  
- **`pnpm verify`** — CI-parity: smoke + **`pnpm prompt:check`** + Promptfoo **compact** + automation (see [`docs/promptfoo-suites.md`](docs/promptfoo-suites.md)). Extended deterministic Promptfoo: workflow [`prompt-eval-extended.yml`](.github/workflows/prompt-eval-extended.yml) (`pnpm promptfoo:eval:full`).  
- **`pnpm promptfoo:eval:full`** — expanded + domain + classifier + deterministic red-team (echo-only).  
- **`pnpm promptfoo:eval:rc`** — full Promptfoo + `prompt:check` + `observability:report` (deterministic RC slice; no Langfuse API).  
- **`pnpm release:rc-signoff`** — ordered local chain: `rust:deps` + `verify` + `promptfoo:eval:full` + `observability:report` + `runtime-b02-report.ps1` (see [`docs/release-readiness.md`](docs/release-readiness.md)); add `-TauriBuild` via `pnpm release:rc-signoff -- -TauriBuild` for bundle + artifact report.  
- **`pnpm release:bundle-report`** — JSON summary under `src-tauri/target/release/bundle/` after `pnpm tauri build`.  
- **`pnpm mcp:precheck`** — toolchain + MCP baseline JSON (optional before enabling MCP in Cursor; see [`docs/mcp-setup.md`](docs/mcp-setup.md)).  
- **`pnpm mcp:local-report`** — report-only: server **ids** in `.cursor/mcp.local.json` (no env values); optional after editing local MCP.  
- **`pnpm mcp:local-sanity`** — placeholder warnings for `mcp.local.json` (`REPLACE_*`, default PAT).  
- **`pnpm litellm:health`** — LiteLLM proxy `/health/liveliness` (optional `LITELLM_BASE_URL`).  
- **`pnpm operator:readiness`** — JSON roll-up: MCP precheck + local sanity + LiteLLM ping + `human_only_actions` ([`docs/local-models.md`](docs/local-models.md)).  
- **`pnpm metrics:weekly`** — JSON snapshot (observability + LiteLLM health); **`pnpm metrics:weekly:save`** → `reports/` (gitignored). See [`docs/weekly-benchmark-loop.md`](docs/weekly-benchmark-loop.md).  
- **Rust dependency policy:** [`docs/rust-dependency-security.md`](docs/rust-dependency-security.md); local: `pnpm rust:deps` (also in CI).  
- **Real stack:** `pnpm tauri dev`, [`docs/runtime-bringup.md`](docs/runtime-bringup.md), [`docs/verification-lanes.md`](docs/verification-lanes.md).

## Observability (optional)

Non-blocking Sentry / Langfuse: [`docs/runtime-observability.md`](docs/runtime-observability.md). Config: `pnpm observability:report`, `pnpm observability:check`. **Live:** optional inspect panel (same doc, § In-app inspect / debug).

## Delivery

One milestone at a time; build and test after changes; note assumptions and blockers. For **Claude Code** (secondary review contour), start from [`CLAUDE.md`](CLAUDE.md) + [`docs/agent-delegation-policy.md`](docs/agent-delegation-policy.md); canonical rules remain in `docs/ai-rules-base.md`.
