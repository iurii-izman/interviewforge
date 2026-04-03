# InterviewForge Stack Setup

## Objective

Set up the local development stack before generating application code.

This phase is about:

- workstation readiness
- tool installation
- Cursor control-plane verification
- repo bootstrap readiness

It is not yet about implementing InterviewForge features.

---

## 1. Repository and Filesystem

- repository root: `C:\dev\interviewforge`
- keep project outside OneDrive
- keep SQLite, cargo and node artifacts local only

---

## 2. Required Local Tools

## Mandatory

- Git
- Cursor
- PowerShell
- Rust stable MSVC toolchain
- Node.js LTS
- pnpm

## Strongly recommended

- `just`
- `mise`
- `SQLiteStudio` or `DB Browser for SQLite`
- `Lefthook`

## Rust quality tools

- `cargo fmt`
- `cargo clippy`
- `cargo nextest`
- `cargo audit`
- `cargo deny`

## JS/TS quality tools

- TypeScript strict mode
- optional: `Biome`

---

## 3. Cursor Configuration

The repository already includes:

- `AGENTS.md`
- `.cursor/rules/*`
- `.cursor/mcp.json`
- `docs/spec.md`
- `docs/tasks.md`
- `docs/implementation-plan.md`

Before coding, verify that Cursor can see and use these files.

---

## 4. MCP Baseline

Recommended initial MCP stack:

- `Context7`
- `GitHub`
- `Linear`
- `Playwright` later, once UI work starts

Do not overload Cursor with unnecessary MCP servers at the start.

---

## 5. Runtime Integration Targets

These are part of the intended architecture and must be reflected in scaffolding decisions:

- Tauri 2
- Solid.js
- SQLite
- LiteLLM
- Deepgram
- Windows Credential Vault

---

## 6. Engineering Constraints

- use Tauri channels for transcript and hint streaming
- minimize Tauri capabilities
- keep secrets out of SQLite
- keep MVP structure flat
- treat performance claims as targets until benchmarked
- Russian-first for MVP

---

## 7. Pre-Coding Deliverables

Before real implementation starts, the repo should contain:

- generated Tauri/Solid scaffold
- working package and cargo manifests
- minimal buildable shell app
- docs and rules preserved
- prompts folder preserved
- fixtures folder preserved

---

## 8. Exit Criteria for Setup Phase

- local toolchain is installed
- Cursor opens repo with rules and docs visible
- scaffold builds locally
- no secrets in repo
- base project tree is stable
