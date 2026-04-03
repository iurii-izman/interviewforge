# InterviewForge AI Vibe Engineering Station 2026-2027

## Goal

Построить не просто проект, а рабочую AI-станцию, в которой агент делает максимум инженерной работы, а человек вмешивается только в product decisions, secrets, Windows-specific validation и final sign-off.

---

## 1. Base Workstation Layout

### Filesystem

- repo roots outside OneDrive
- preferred root: `C:\dev`
- project: `C:\dev\interviewforge`
- optional shared tools/configs: `C:\dev\_tooling`

### Why

- стабильнее file watching;
- меньше проблем с SQLite, cargo, node_modules;
- меньше риска конфликтов синхронизации;
- проще reproducible paths для агентов и скриптов.

---

## 2. Core Local Toolchain

### Mandatory

- `Cursor` as primary IDE/agent surface
- `Git`
- `Rust stable-msvc`
- `Node.js LTS`
- `pnpm`
- `PowerShell`

### Strongly recommended

- `mise`
  - pin Node, Python and other tool versions per project
- `just`
  - one command surface for dev/build/test/bench tasks
- `Lefthook`
  - git hooks for format, lint, lightweight checks
- `SQLiteStudio` or `DB Browser for SQLite`
  - inspect data quickly without writing debug UI

### Rust quality layer

- `cargo fmt`
- `cargo clippy`
- `cargo nextest`
- `cargo audit`
- `cargo deny`

### Frontend quality layer

- `TypeScript strict`
- `Biome` for formatting/linting if you want one fast tool instead of a fragmented JS toolchain

---

## 3. Cursor as the Primary Agent Surface

### Enable and use deliberately

- project rules
- Memories only for stable project facts, not as source of truth
- Background Agents for non-Windows tasks
- Bugbot for PR review if GitHub is in use

### Use Cursor locally for

- Windows-specific Tauri work
- Solid.js UI
- app wiring
- prompt files
- CRUD and schema work

### Use Background Agent for

- docs and prompt cleanup
- pure logic refactors
- tests
- report/export features
- PR-sized implementation chunks

### Do not use Background Agent for

- WASAPI verification
- Windows credential storage validation
- hotkey validation
- packaging validation

---

## 4. MCP Stack That Actually Improves Output

## Tier 1: install first

- `Context7`
  - current library docs for Tauri, Solid, LiteLLM and related dependencies
- `GitHub`
  - issues, PRs, file context, repo search
- `Linear`
  - structured backlog for agents instead of vague chat instructions

## Tier 2: add when UI work starts

- `Playwright`
  - browser/UI verification and regression checks

## Tier 3: optional

- `Microsoft Learn` or equivalent docs server
  - useful for Windows/WebView2 details
- observability-oriented MCPs later
  - only after telemetry exists

### MCP rule

Keep the stack short and purposeful.  
The right set is usually 3-5 high-value servers, not a giant catalog.

---

## 5. LLM Control Plane

### Runtime

- `LiteLLM` as the main routing layer
- provider-specific credentials in Windows Credential Vault
- file-based prompts in repo

### Why LiteLLM is worth it early

- one API surface across providers
- routing and fallback
- cost accounting
- ability to swap models without rewriting the app

### Recommended later-stage additions

- `Langfuse`
  - prompt, trace and cost observability
- `Promptfoo`
  - prompt regression tests and evaluation sets

### Rule

Prompts are code. They must be versioned, reviewed and benchmarked.

---

## 6. Tauri-Specific Engineering Rules

### Security

- keep capabilities explicit
- keep permissions minimal
- do not allow all commands broadly
- separate windows and capabilities intentionally

### Streaming architecture

- use typed, streaming-friendly backend-to-frontend plumbing for transcript and hints
- prefer Tauri channels over generic events for transcript and hint streaming
- avoid stringly-typed, ad hoc event payloads

### Storage

- SQLite for structured app data
- markdown/files for prompts and exports
- no secrets in SQLite

### Reliability

- structured logging
- retry with backoff
- circuit breaker on repeated provider failures
- explicit user-visible status states

---

## 7. Project Files That Turn Cursor into an Engineering System

### Required

- `AGENTS.md`
- `.cursor/rules/general.mdc`
- `.cursor/rules/rust-backend.mdc`
- `.cursor/rules/solid-ui.mdc`
- `.cursor/rules/tauri-security.mdc`
- `.cursor/rules/prompts-and-evals.mdc`
- `docs/spec.md`
- `docs/implementation-plan.md`
- `docs/tasks.md`
- `docs/copy-sheet.md`
- `docs/benchmarks.md`
- `fixtures/audio/`
- `fixtures/transcripts/`
- `fixtures/expected/`

### Why this matters

If these files exist, Cursor behaves like an informed project agent.  
If they do not, Cursor behaves like a strong autocomplete engine with unstable assumptions.

---

## 8. Recommended Operating Model

### The loop

1. spec
2. implementation plan
3. tasks
4. Cursor milestone prompt
5. local validation
6. Bugbot/review
7. merge

### The discipline

- no big-bang prompts
- no undocumented refactors
- no prompt-only architecture
- every major feature gets:
  - task doc
  - exit criteria
  - test path
  - benchmark implication

---

## 9. Human Work That Should Not Be Delegated

- pricing and public claims approval
- privacy/compliance wording approval
- provider credential entry
- Windows audio capture validation
- release sign-off
- benchmark sign-off

Everything else should trend toward agent execution.

---

## 10. Extra Tools and Services Worth Considering

### Strong additions

- `Linear`
  - better than free-form notes for agent-facing backlog
- `Sentry`
  - later, for real-world crash/error visibility after MVP
- `Langfuse`
  - later, for LLM traces and prompt comparison
- `Promptfoo`
  - later, for prompt regression and golden test sets
- `Git worktrees`
  - for parallel branches or parallel agent tasks

### Nice-to-have

- `Zed`
  - lightweight fallback editor when Cursor is too heavy on RAM
- `obsidian` or any local notes vault
  - only if it feeds actual story cards, prompts or benchmark notes

### Not recommended early

- too many MCP servers
- cloud sync complexity
- self-hosting everything before product-market proof
- multi-provider STT from day one

---

## 11. Budget Priorities

If budget is constrained, spend in this order:

1. Cursor
2. model/runtime costs for actual sessions
3. GitHub and issue tracking hygiene
4. observability/evals
5. extra convenience tools

Do not spend on vanity tooling before the end-to-end MVP works.

---

## 12. Practical Station Blueprint

### Minimal strong setup

- Cursor
- GitHub
- LiteLLM
- Deepgram
- Tauri 2
- Solid.js
- SQLite
- just
- Lefthook
- cargo fmt/clippy/nextest
- Context7 MCP
- GitHub MCP

### Full AI engineering station

- everything above
- Linear MCP
- Playwright MCP
- Bugbot
- Langfuse
- Promptfoo
- cargo audit
- cargo deny
- Biome
- mise
- SQLiteStudio
- git worktrees

---

## 13. Recommended Next Moves

1. Create repo at `C:\dev\interviewforge`
2. Put spec and control-plane files into repo before coding
3. Install Cursor MCP core stack
4. Run Prompt 1 from the prompt pack
5. Approve generated rules/docs
6. Move through milestones in order
7. Add Langfuse and Promptfoo only after the first end-to-end loop works

---

## 14. Sources

- Cursor changelog on Background Agent, Bugbot, Memories and one-click MCP: [cursor.com/en-US/changelog/1-0](https://cursor.com/en-US/changelog/1-0)
- Cursor docs on tools/MCP: [cursor.com/docs/tools](https://cursor.com/docs/tools)
- Cursor docs on rules: [cursor.com/docs/context/rules](https://cursor.com/docs/context/rules)
- Cursor docs on Background Agents: [cursor.com/docs/background-agent](https://cursor.com/docs/background-agent)
- LiteLLM docs: [docs.litellm.ai](https://docs.litellm.ai/)
- Deepgram pricing and Nova-3 references: [deepgram.com/pricing](https://deepgram.com/pricing)
- Tauri v2 capabilities: [v2.tauri.app/security/capabilities](https://v2.tauri.app/security/capabilities/)
- Tauri v2 events vs channels guidance: [v2.tauri.app/develop/calling-frontend](https://v2.tauri.app/develop/calling-frontend/)
- Tauri v2 global shortcut plugin: [v2.tauri.app/plugin/global-shortcut](https://v2.tauri.app/plugin/global-shortcut/)
- Linear official MCP docs: [linear.app/docs/mcp](https://linear.app/docs/mcp)
- Playwright MCP: [github.com/microsoft/playwright-mcp](https://github.com/microsoft/playwright-mcp)
- Context7 MCP: [context7.com](https://context7.com/)
- Langfuse docs: [langfuse.com/docs](https://langfuse.com/docs)
- Promptfoo docs: [promptfoo.dev/docs/intro](https://www.promptfoo.dev/docs/intro/)
- mise docs: [mise.jdx.dev](https://mise.jdx.dev/)
- just docs: [just.systems](https://just.systems/)
- Lefthook docs: [lefthook.dev](https://lefthook.dev/)
- Biome docs: [biomejs.dev](https://biomejs.dev/)
- cargo-nextest docs: [nexte.st](https://nexte.st/)
- cargo-audit: [github.com/RustSec/rustsec/tree/main/cargo-audit](https://github.com/RustSec/rustsec/tree/main/cargo-audit)
- cargo-deny docs: [embarkstudios.github.io/cargo-deny](https://embarkstudios.github.io/cargo-deny/)
