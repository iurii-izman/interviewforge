# InterviewForge Agent Rules

**Canonical policy:** [`docs/ai-rules-base.md`](docs/ai-rules-base.md) — read it for full rules; this file is the **quick entrypoint**.

## Mission (summary)

Windows-first, local-first **Tauri 2** app: live interview support, practice, and review. **Not** stealth, **not** anti-proctoring, **not** autonomous answers. Conservative privacy wording.

## Where to look

| Need | Doc / path |
|------|------------|
| Full agent + governance rules | [`docs/ai-rules-base.md`](docs/ai-rules-base.md) |
| Cursor first-turn prompt | [`docs/cursor-start-prompt.md`](docs/cursor-start-prompt.md) |
| MCP baseline, local auth, exclusions | [`docs/mcp-setup.md`](docs/mcp-setup.md) |
| Editor rules by file type | [`.cursor/rules/`](.cursor/rules/) |
| Product spec | [`docs/spec.md`](docs/spec.md) |
| Milestones | [`docs/tasks.md`](docs/tasks.md) |
| LLM routing (LiteLLM aliases / paths) | [`docs/llm-routing.md`](docs/llm-routing.md) |
| Benchmarks + measured discipline | [`docs/benchmarks.md`](docs/benchmarks.md), `pnpm benchmark:evidence` after lane 3 |
| Rust dependency / security governance | [`docs/rust-dependency-security.md`](docs/rust-dependency-security.md), `pnpm rust:deps` |
| Draft / process vault (not canonical) | [`Interviewforge-obsidian/`](Interviewforge-obsidian/README.md), [`docs/obsidian-vault.md`](docs/obsidian-vault.md) |

## Verification (short)

- **`pnpm smoke`** — compile + Rust unit tests (not real Tauri/runtime).  
- **`pnpm test:automation`** (= `pnpm test:acceptance`) — mock-backed Playwright.  
- **`pnpm verify`** — CI-parity: smoke + Promptfoo + automation.  
- **Rust dependency policy:** [`docs/rust-dependency-security.md`](docs/rust-dependency-security.md); local: `pnpm rust:deps` (also in CI).  
- **Real stack:** `pnpm tauri dev`, [`docs/runtime-bringup.md`](docs/runtime-bringup.md), [`docs/verification-lanes.md`](docs/verification-lanes.md).

## Observability (optional)

Non-blocking Sentry / Langfuse: [`docs/runtime-observability.md`](docs/runtime-observability.md). Config: `pnpm observability:report`, `pnpm observability:check`.

## Delivery

One milestone at a time; build and test after changes; note assumptions and blockers. No `CLAUDE.md` — use this file + `docs/ai-rules-base.md` to avoid duplicate drift.
