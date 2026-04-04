# Agent delegation policy (InterviewForge)

**Canonical product and safety rules:** [`ai-rules-base.md`](ai-rules-base.md).  
**Task and model routing (tables):** [`model-task-scorecard.md`](model-task-scorecard.md).  
**Quick index:** [`../AGENTS.md`](../AGENTS.md).  
**Claude Code pointer:** [`../CLAUDE.md`](../CLAUDE.md).

This document defines **who does what** in multi-agent workflows. It does not restate product boundaries from `ai-rules-base.md`.

---

## 1. Agents (roles)

| Role | Typical client | Responsibility |
|------|----------------|----------------|
| **Primary** | Cursor (or human + any chosen implementer) | Owns the active change: feature coding, targeted fixes, running agreed verification, producing the PR-shaped diff the human expects. |
| **Secondary** | Claude Code, Codex, or another review-oriented agent | Review, validation, architecture write-ups, security review, batch refactor *plans* or *small* mechanical edits only when explicitly scoped. Does not replace human merge approval. |

**Rule:** One **primary** per branch or work item at a time. Secondaries may run in parallel **read-only** review modes or on copies; avoid two primaries editing the same files without human coordination.

---

## 2. Task taxonomy

| Type | Definition |
|------|------------|
| **Active feature coding** | Implementing or changing app behavior, UI, IPC, or providers per spec/tasks. |
| **Review / validation** | Reading diffs, checking tests, suggesting fixes, CI parity, consistency with docs. |
| **Architecture decisions** | Tradeoffs affecting structure, boundaries, or long-lived patterns (often ADR-style outcomes in `docs/`). |
| **Git hygiene** | Branch naming, commit granularity, rebase vs merge guidance, avoiding noisy history (no destructive git ops without explicit human request). |
| **Docs** | Canonical `docs/*`, README control-plane lists, rules alignment — not Obsidian drafts. |
| **Prompt engineering** | `prompts/*`, contracts, Promptfoo configs, fixtures — must stay parser-compatible unless spec + tests move together. |
| **Security review** | Capabilities, command surface, secret handling, dependency risk, threat-relevant changes. |
| **Batch refactoring** | Wide renames, cross-cutting mechanical changes touching many modules/files. |

---

## 3. Delegation rules

### 3.1 Primary vs secondary by default

- **Primary** handles **active feature coding** and **small, local docs** that are part of the same change (e.g. updating `docs/prompt-output-contract.md` when prompts change).
- **Secondary** handles **review / validation**, **security review** (first pass), **architecture decisions** (draft for human sign-off), **git hygiene** (advisory), and **prompt engineering** *review* (suggest edits; primary or human applies if agreed).
- **Batch refactoring:** secondary may propose a plan and incremental steps; **primary or human** executes unless the human explicitly assigns execution to secondary with a bounded scope.

### 3.2 Escalate to human

Escalate (stop and ask) when:

- Requirements conflict with [`spec.md`](spec.md) or [`ai-rules-base.md`](ai-rules-base.md) and the human asked to “just implement.”
- A change **broadens** Tauri capabilities, adds new Rust crates, or touches **secret storage / credential paths** — confirm against §3.3 (manual gate) and [`rust-dependency-security.md`](rust-dependency-security.md) for crates.
- Agents disagree on approach after one exchange; do not loop silently.
- Verification is **ambiguous** (e.g. “works on my machine” vs CI) and the task claimed production readiness.
- The task touches **MCP baseline** (`.cursor/mcp.json`) or **canonical policy files** — human must confirm intent.

### 3.3 Manual confirmation before merge (human gate)

The following require **explicit human approval** before merging to the mainline (primary may prepare; human decides):

| Change class | Why |
|--------------|-----|
| New or broader **Tauri capabilities** / command surface | Security boundary. |
| New **Rust dependencies** | Policy in [`rust-dependency-security.md`](rust-dependency-security.md); run `pnpm rust:deps` as required. |
| **MCP** committed baseline or documented exclusions | Affects all agents; update `ai-rules-base.md` §9 and `mcp-setup.md`. |
| Edits to **`docs/ai-rules-base.md`** | Canonical truth; coordinate `AGENTS.md` / `.cursor/rules/` if needed. |
| **Breaking** IPC or prompt **output contracts** | Needs TS/Rust/parser/tests/evals updated together. |

### 3.4 No autopilot without review

Do **not** complete end-to-end without human or secondary review:

- **Security review** tasks.
- **Batch refactoring** beyond a tight, human-defined file list.
- **Architecture decisions** that lock in new boundaries (output: draft + options; human picks).
- **Prompt engineering** that changes shipped prompt text or markers (`[TYPE]` / `[ANSWER]` / `[ADVICE]`) without `pnpm prompt:check` and relevant Promptfoo paths.
- **Destructive git** (force push, hard reset on shared branches, history rewrite).

**Review** here means: another agent pass, or human sign-off, or CI green plus explicit checklist — not “model said it’s fine.”

---

## 4. Compatibility with existing repo docs

- **MCP extended classes** (Filesystem, Memory, SQLite, Obsidian, Sentry admin tooling): policy in [`mcp-setup.md`](mcp-setup.md); local-only unless baseline is explicitly changed (human gate §3.3).
- **Obsidian** remains non-canonical for executable truth; see [`obsidian-vault.md`](obsidian-vault.md).
- **Langfuse / Sentry / Promptfoo** operational detail stays in [`langfuse.md`](langfuse.md), [`sentry.md`](sentry.md), [`promptfoo.md`](promptfoo.md); agents use them when the task touches those systems.
- **Cursor rules** remain editor-scoped; they must **not** contradict `ai-rules-base.md`.

---

## 5. Changing this document

If delegation norms or task types change:

1. Update this file and [`model-task-scorecard.md`](model-task-scorecard.md) together.  
2. Add a short pointer in [`ai-rules-base.md`](ai-rules-base.md) policy stack if the stack itself changes.  
3. Update [`../AGENTS.md`](../AGENTS.md) if the quick index should surface new links.
