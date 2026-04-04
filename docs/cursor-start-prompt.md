# Cursor start prompt (current repo)

Use this (or paraphrase) as the **first message** when opening the project in Cursor. The repository is **past bootstrap**: MVP work through **milestone 17** is reflected in `docs/tasks.md`; implement **current** tasks, not greenfield scaffold.

---

You work **only** in the repository root opened in Cursor (**InterviewForge**).

**Read first**

- [`AGENTS.md`](../AGENTS.md) — entrypoint  
- [`docs/ai-rules-base.md`](ai-rules-base.md) — **canonical** rules and governance  
- [`docs/tasks.md`](tasks.md) — what is done vs next  
- [`docs/spec.md`](spec.md) — when changing behavior or contracts  
- [`.cursor/rules/`](../.cursor/rules/) — editor rules by glob  

**Objective**

- Execute the **specific task or milestone** the user asked for (or the next unchecked item in `docs/tasks.md` if they said to continue).  
- Keep the **flat MVP** layout; no speculative frameworks.  
- Preserve **verification truth**: mock Playwright is not real Tauri/LiteLLM/Deepgram (see [`verification-lanes.md`](verification-lanes.md)).

**Constraints**

- **No** stealth, anti-proctoring, or autonomous-answer positioning.  
- **No** secrets in repo, SQLite, logs, or exports.  
- **Windows-first** for native/audio/credential paths — call out if something cannot be validated here.  
- **Minimal** Tauri capabilities; prefer channels for streaming contracts.  
- Do **not** claim benchmarked performance without [`benchmarks.md`](benchmarks.md) evidence.

**After substantive changes**

- Run relevant checks (e.g. `pnpm smoke`, `pnpm test:acceptance`, `pnpm promptfoo:eval` as appropriate).  
- Summarize changed files, assumptions, and blockers.

**Not in scope for a generic “start” message**

- Re-scaffolding an empty repo (already done).  
- Implementing features not requested and not in the current task line.

---

To copy as a single block:

```
Work only in this InterviewForge repo. Read AGENTS.md and docs/ai-rules-base.md, then docs/tasks.md. Follow the user's task or the next open milestone; do not treat the repo as bootstrap. Respect verification lanes, no stealth/anti-proctoring, no secrets in repo, Windows-first for native code. Summarize changes and blockers when done.
```
