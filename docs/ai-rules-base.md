# AI rules base (canonical)

**Single source of truth** for agent behavior, product boundaries, and governance in this repository. Other files should **summarize or scope**, not contradict this document.

| Layer | Role |
|-------|------|
| **This file** | Full canonical policy (human- and agent-readable). |
| [`AGENTS.md`](../AGENTS.md) | Short entrypoint and links for Cursor/Codex-style agents. |
| [`.cursor/rules/`](../.cursor/rules/) | Editor-enforced snippets by glob; must stay aligned with this base. |
| [`docs/mcp-setup.md`](mcp-setup.md) | MCP servers: baseline, local auth, exclusions. |
| [`docs/cursor-start-prompt.md`](cursor-start-prompt.md) | Suggested first-turn instructions for Cursor (current repo state). |

No separate `CLAUDE.md` — it would duplicate `AGENTS.md` + this file and drift. Claude/Codex sessions should read `AGENTS.md` and this document.

---

## 1. Mission and product

Build **InterviewForge** as a **Windows-first**, **local-first** **Tauri 2** desktop app for live interview support, practice, and review.

### Boundaries (non-negotiable)

- **Not** a stealth or anti-proctoring tool; do not add invisible overlays, anti-screen-share features, or language that implies evasion.
- **Not** an autonomous answering tool; hints assist the user, not replace them.
- **Privacy**: claims must be precise and conservative (local storage by default; STT/LLM go to configured providers).

---

## 2. Stack (reference)

- **Frontend:** Solid.js, TypeScript, Vite  
- **Backend:** Rust, Tauri 2  
- **Data:** SQLite (no secrets in DB)  
- **External (runtime):** LiteLLM, Deepgram (optional per flow)

---

## 3. Architecture and code quality

- **Flat MVP structure** — avoid speculative abstractions.
- **Typed contracts**, deterministic behavior, explicit error states.
- **File-based prompts** under `prompts/` — versioned artifacts; see [`prompt-pack.md`](prompt-pack.md).
- **Performance / accuracy:** treat latency, RAM, and accuracy claims as **targets** until [`benchmarks.md`](benchmarks.md) has measured rows — do not assert benchmarked numbers without data.
- **Secrets:** never in SQLite, logs, exports, or committed files.

---

## 4. Tauri and security

- Capabilities **minimal** and explicit; narrow command surface.
- Every command and plugin is a **security boundary**.
- Prefer **Tauri channels** over generic events for transcript and hint streaming.
- **Windows-specific** behavior (audio, credentials, packaging) must be validated on Windows — do not assume CI covers it.

---

## 5. UI and live hints (Solid)

- Preserve reactivity; small, stable state; streaming-friendly UI.
- **Always visible:** status, provider/model, cost; **do not** bury emergency controls.
- Live hint surfaces: **short**, structured; avoid long prose.

---

## 6. Prompts and evaluations

- Preserve output contract **`[TYPE]` / `[ANSWER]` / `[ADVICE]`** and parser compatibility unless spec and tests change together.
- Ground content in user context; **do not invent** metrics, achievements, or facts.
- When prompt behavior changes: update fixtures, Promptfoo configs, and [`prompt-output-contract.md`](prompt-output-contract.md) as needed.

---

## 7. Verification lanes (truthful)

Do not treat **mock-backed Playwright** as proof of real Tauri + LiteLLM + Deepgram.

| Lane | Commands | Proves |
|------|----------|--------|
| Compile + unit | `pnpm smoke` | Vite build, `cargo check`/`test` for `src-tauri`. |
| Automation / mock UI | `pnpm test:automation` (alias `pnpm test:acceptance`), part of `pnpm verify` | UI + contracts with `AUTOMATION_MODE` / `src/testkit/`. |
| Real runtime | `pnpm tauri dev`, [`runtime-bringup.md`](runtime-bringup.md), optional `scripts/runtime-b02-report.ps1` | Real IPC, SQLite, services (local/manual). |

Details: [`verification-lanes.md`](verification-lanes.md).

---

## 8. Observability (optional)

- **Sentry** (Rust + optional browser) and **Langfuse** (Rust LLM path) are **non-blocking**; omit env vars for normal dev.
- Config snapshot: `pnpm observability:report`; env listing: `pnpm observability:check`.
- Reports do **not** prove events reached dashboards — see [`runtime-observability.md`](runtime-observability.md).

---

## 9. MCP governance (summary)

**Committed baseline** (in [`.cursor/mcp.json`](../.cursor/mcp.json)):

| Server id | Transport | Purpose |
|-----------|-----------|---------|
| `context7` | `npx @upstash/context7-mcp@latest` | Up-to-date library/docs lookup. |
| `github` | `npx @modelcontextprotocol/server-github` | Repo/issue/PR context (token **local**). |
| `linear` | Remote URL `https://mcp.linear.app/mcp` | Backlog/issues (OAuth via Cursor). |
| `playwright` | `npx` + args `@playwright/mcp@latest` (see `.cursor/mcp.json`) | Browser/UI tooling in agent. |

**Local-only:** `.cursor/mcp.local.json` (gitignored) — tokens, overrides, experimental servers. Example: [`.cursor/mcp.local.example.json`](../.cursor/mcp.local.example.json).

**Intentionally not MCP here:** Langfuse, Sentry, Obsidian — runtime or workflow tools, not Cursor MCP dependencies (see [`mcp-setup.md`](mcp-setup.md)).

**Do not** commit secrets, PATs, or OAuth material. **Do not** add MCP servers to the committed baseline without updating this section and `mcp-setup.md`.

---

## 10. Delivery discipline

- **One milestone / task at a time** — follow [`tasks.md`](tasks.md) and [`implementation-plan.md`](implementation-plan.md).
- After substantive work: build/test, summarize changes, assumptions, and blockers.
- Align with [`spec.md`](spec.md) for contracts and UX.

---

## 11. Changing this document

If you change product boundaries, verification truth model, or MCP baseline, update:

1. This file  
2. [`AGENTS.md`](../AGENTS.md) if the entrypoint must reflect it  
3. [`.cursor/rules/general.mdc`](../.cursor/rules/general.mdc) if always-on editor rules must match  
4. [`docs/mcp-setup.md`](mcp-setup.md) for MCP-only details  
5. [`README.md`](../README.md) control-plane list if discoverability matters  
