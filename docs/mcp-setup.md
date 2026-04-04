# MCP setup and governance

## Role of MCP in this repo

MCP servers extend **Cursor** (and similar clients) with tools for **docs lookup, GitHub, backlog, and browser automation**. They are **not** the app runtime (no LiteLLM/Deepgram/STT inside MCP).

**Canonical policy excerpt:** [`docs/ai-rules-base.md`](ai-rules-base.md) §9. This file is the **operational detail** for MCP.

---

## Committed baseline (versioned)

File: **`.cursor/mcp.json`** (committed).

| Server id | Configuration | Purpose |
|-----------|---------------|---------|
| `context7` | `npx -y @upstash/context7-mcp@latest` | Current library/framework docs (prefer over guessing APIs). |
| `github` | `npx -y @modelcontextprotocol/server-github` | Repository, issues, PRs (**requires PAT locally** — see below). |
| `linear` | URL `https://mcp.linear.app/mcp` | Linear backlog; OAuth through Cursor. |
| `playwright` | `npx` with args `["@playwright/mcp@latest"]` per `mcp.json` | Browser automation / UI inspection from the agent. |

Changing the baseline (add/remove/rename server) requires updating **both** `mcp.json` and this document, and **§9 of `ai-rules-base.md`**.

---

## Local-only configuration

- **Path:** `.cursor/mcp.local.json` — **gitignored** (see `.gitignore`).  
- **Use for:** `GITHUB_PERSONAL_ACCESS_TOKEN`, experimental servers, or replacements Cursor merges with baseline (behavior depends on Cursor version — prefer Cursor MCP UI + docs).  
- **Example:** [`.cursor/mcp.local.example.json`](../.cursor/mcp.local.example.json) — copy to `mcp.local.json` and fill secrets **never** commit.

**Rule:** no tokens, OAuth secrets, or machine-specific paths in committed files.

---

## Per-server notes

### Context7

- If startup fails: confirm `npx` works, restart Cursor after Node/pnpm changes.  
- Use per project rules: fetch docs for libraries you are touching.

### GitHub

- PAT belongs in **local** config or env as required by the server; see example file.  
- Do not paste PATs into chat or commit them.

### Linear

- Remote MCP + Cursor OAuth is the supported path; no repo-stored Linear secrets.

### Playwright

- Ensure `npx @playwright/mcp@latest` runs on the machine if the agent will drive the browser.  
- Disable or ignore when not doing UI work to reduce noise.

---

## Intentionally excluded from MCP (committed baseline)

These stay **out** of `.cursor/mcp.json` by design:

| System | Reason |
|--------|--------|
| **Langfuse** | Runtime LLM observability; belongs in app/env, not Cursor MCP. |
| **Sentry** | Runtime error monitoring; same as above. |
| **Obsidian** | Local vault / process asset; not a required agent tool server. |

Promptfoo, CI, just, lefthook, etc. are part of **engineering workflow** — they are **not** MCP servers here unless explicitly added later with doc updates.

---

## Recommended when onboarding

1. Copy `.cursor/mcp.local.example.json` → `.cursor/mcp.local.json` if you need GitHub token wiring.  
2. Confirm Context7 and Playwright start without errors.  
3. Connect Linear in Cursor if you use it.  
4. Do not add Langfuse/Sentry as MCP without a project decision and doc update.

---

## What MCP is not

- Not a substitute for **`pnpm verify`**, **`pnpm tauri dev`**, or [`runtime-bringup.md`](runtime-bringup.md).  
- Not a place for **app** secrets (LiteLLM, Deepgram, etc.) — those use app settings + OS credential store per spec.
