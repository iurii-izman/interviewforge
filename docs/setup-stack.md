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

## 2. Required local tools

**Low RAM (≈8 GB) on Windows:** read [`workstation-hardening.md`](workstation-hardening.md) and the committed [`src-tauri/.cargo/config.toml`](../src-tauri/.cargo/config.toml) (`jobs = 1`).

## Mandatory

- Git
- Cursor
- PowerShell
- Rust stable MSVC toolchain
- Node.js LTS (repo pins **22** in [`.nvmrc`](../.nvmrc); `package.json` has `engines.node`)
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

## 4. MCP workstation

The repo ships a **committed baseline** in `.cursor/mcp.json` (Context7, GitHub, Linear, Playwright). **Extended** MCP (Filesystem, Memory, SQLite, Obsidian, Sentry admin) stays **local-only** per [`mcp-setup.md`](mcp-setup.md).

- **Class policy, extended servers, onboarding, safe usage:** [`mcp-setup.md`](mcp-setup.md)  
- **Recipes (GitHub PAT + extended):** [`mcp-local-recipes.md`](mcp-local-recipes.md) and `.cursor/mcp.local.example.json`

**Practice:** Context7 + GitHub PAT when needed; Linear OAuth if used; Playwright only for UI work; add extended servers sparingly with allowlists from the docs.

---

## 5. Runtime integration targets

These are part of the intended architecture and must be reflected in scaffolding decisions:

- Tauri 2
- Solid.js
- SQLite
- LiteLLM (OpenAI-compatible gateway — app defaults to `http://127.0.0.1:4000`)
- Deepgram
- Windows Credential Vault

**LiteLLM operator layer (optional at clone time):** example proxy config and local-first routing (Ollama, OpenRouter, secrets model) live in [`docs/local-models.md`](local-models.md) and [`config/litellm/`](../config/litellm/README.md). No proxy is required to build or run mock-backed tests.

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
