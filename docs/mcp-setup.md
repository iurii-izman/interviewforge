# MCP setup and governance

## Role of MCP in this repo

MCP servers extend **Cursor** (and similar clients that read `.cursor/mcp.json`) with tools for **docs lookup, GitHub, backlog, browser automation**, and—**only if you add them locally**—broader filesystem, memory, DB, or admin APIs. They form the **AI engineering workstation surface**: optional, layered, and separate from the **InterviewForge app runtime** (no LiteLLM / Deepgram / STT inside MCP).

**Canonical summary:** [`docs/ai-rules-base.md`](ai-rules-base.md) §9.  
**This file** is the **operational source**: class policy, baseline vs local-only, extended server guidance, onboarding, merge rules, exclusions, change control.

---

## Configuration layers (precedence)

| Layer | Path | In git | Purpose |
|-------|------|--------|---------|
| **Baseline** | [`.cursor/mcp.json`](../.cursor/mcp.json) | Yes | Small committed set: same for every clone; **no secrets, no `env` blocks**. |
| **Local overrides** | `.cursor/mcp.local.json` | No (gitignored) | PATs, allowlisted paths, experimental or high-trust servers. |
| **Copy-paste recipes** | [`docs/mcp-local-recipes.md`](mcp-local-recipes.md) | Yes | Valid JSON fragments; not loaded by Cursor until copied into local file. |
| **Example local file (GitHub)** | [`.cursor/mcp.local.example.json`](../.cursor/mcp.local.example.json) | Yes | GitHub PAT template only; **never** put a real token in this path. |
| **Extended template (placeholders)** | [`.cursor/mcp.local.extended.example.json`](../.cursor/mcp.local.extended.example.json) | Yes | Optional workstation servers (`filesystem`, `memory`, …) with `REPLACE_*` placeholders only. |

**Merge intent:** local `mcpServers` entries **override or add** by server **id**. Servers defined only in `mcp.json` remain unless fully replaced by a same-id block in local (verify in your Cursor version). **Do not** commit `.cursor/mcp.local.json`.

---

## Local-only MCP activation runbook

Follow in order; stop when your tier is enough for the task.

1. **Baseline** — After clone, [`.cursor/mcp.json`](../.cursor/mcp.json) is already present. In **Cursor**, open MCP settings and ensure the four baseline servers are available (restart Cursor after Node/toolchain changes).
2. **Toolchain** — From repo root: `pnpm mcp:precheck` (validates JSON, baseline ids, no `env` in committed baseline).
3. **GitHub (optional)** — Copy [`.cursor/mcp.local.example.json`](../.cursor/mcp.local.example.json) → `.cursor/mcp.local.json`, set a real PAT (or rely on `GITHUB_PERSONAL_ACCESS_TOKEN` in the environment), restart Cursor. See Recipe 1 in [`mcp-local-recipes.md`](mcp-local-recipes.md).
4. **Extended workstation (optional)** — Merge entries from [`mcp-local-recipes.md`](mcp-local-recipes.md) and/or [`.cursor/mcp.local.extended.example.json`](../.cursor/mcp.local.extended.example.json) into **one** `mcpServers` object in `.cursor/mcp.local.json`. Replace every `REPLACE_*` and path with **your** machine values. Use the **canonical server ids** in the table below.
5. **Sanity (optional)** — `pnpm mcp:local-report` lists server **ids** present in `mcp.local.json` only (no secret values).
6. **Linear (optional)** — Complete OAuth in Cursor for the committed `linear` entry when you need backlog tools.
7. **Playwright (optional)** — Enable the baseline `playwright` server when UI automation is in scope; disable when idle.

**Canonical extended server ids** (local-only; must not appear in committed `.cursor/mcp.json`):

| Server id | Role |
|-----------|------|
| `filesystem` | Allowlisted directory access |
| `memory` | Vendor memory / persistent agent notes |
| `sqlite-dev` | Dev SQLite file (high trust) |
| `obsidian` | Vault path (high trust) |
| `sentry-workstation` | Sentry **API** / triage MCP (not app DSN) |

---

## Repo-side precheck (no MCP UI, no network)

From repo root:

```powershell
pnpm mcp:precheck
```

Runs [`scripts/mcp-precheck.ps1`](../scripts/mcp-precheck.ps1): `node` / `npx` / `pnpm` on PATH; JSON validity; **committed baseline must not contain `env` on any server** (secrets stay local); optional `.cursor/mcp.local.json` shape only (**contents not printed**); required baseline server ids; **reports which canonical extended ids are present** in `mcp.local.json` (id names only). Ends with **official links** for PAT, Linear, Cursor.

**Optional report-only:** `pnpm mcp:local-report` — lists all server ids defined in `mcp.local.json` without printing `env` values.

**Placeholder / merge sanity:** `pnpm mcp:local-sanity` — warns if `REPLACE_*` or `YOUR_GITHUB_PAT` remain in `mcp.local.json` (still **no** secret values printed).

**Operator bundle:** `pnpm operator:readiness` — JSON snapshot that includes MCP precheck + `mcp:local-sanity` + LiteLLM liveliness + explicit **human_only_actions** (see [`local-models.md`](local-models.md)).

This does **not** enable servers in Cursor, create tokens, or install Playwright browsers.

---

## MCP classes (deployment policy)

Use this table before adding any server. **Undocumented servers are out of policy.**

| Class | Meaning | Where it lives | Default posture |
|-------|---------|----------------|-----------------|
| **Baseline committed** | Same for all clones; reviewed in PR | `.cursor/mcp.json` | Only the four ids in § Committed baseline — **no `env`**, no machine paths |
| **Recommended local-only** | Common next step for one machine | `.cursor/mcp.local.json` | GitHub PAT override (Recipe 1), path-bound tools you explicitly allow |
| **Optional** | Useful for some workflows; higher risk or noise | `.cursor/mcp.local.json` | Enable when task needs it; disable after |
| **Dangerous / high-trust** | Can read/write sensitive data, drive browsers, or mutate state | `.cursor/mcp.local.json` only | Enable **narrowly** and **briefly**; never commit config with secrets or world-writable roots |

**Rule:** Promoting a server from **local-only** to **baseline** requires the checklist in § Adding or promoting a server and human intent (delegation policy: MCP baseline change).

---

## Policy matrix — committed baseline

| Server id | Transport | Auth / secrets | Typical data touched | Sensitivity | When to enable | Class |
|-----------|-----------|----------------|----------------------|-------------|----------------|-------|
| `context7` | stdio (`npx`) | None in repo | Public library/docs via Context7 | Low | Default for implementation work | Baseline |
| `github` | stdio (`npx`) | **PAT** (local env or `mcp.local.json`) | Repo metadata, issues, PRs | Medium | When driving GitHub from the agent | Baseline entry; token **local** |
| `linear` | Remote URL | **OAuth** via Cursor | Backlog/issues | Medium | When using Linear | Baseline |
| `playwright` | stdio (`npx`) | None in repo; browser may be logged in | Page content, URLs, screenshots | **High** | UI / agent browser work only | Baseline |

**Agent rules (enforceable):**

- Do **not** paste PATs, OAuth codes, or session cookies into prompts, commits, or canonical docs.
- Do **not** use MCP to exfiltrate secrets from the repo or OS credential store into chat.
- Treat **Playwright** as **full browser power**: only run against hosts and accounts you accept exposing to the agent session.
- Prefer **narrow GitHub PAT scopes**; rotate if leaked.

---

## Extended workstation MCP (not in committed baseline)

The following are **policy-approved as optional tooling** only when configured in **`mcp.local.json`** (or Cursor UI equivalents). They are **not** added to `.cursor/mcp.json` unless the project explicitly decides otherwise (rare; requires checklist + `ai-rules-base.md` §9).

Use the **canonical server ids** in the [Local-only MCP activation runbook](#local-only-mcp-activation-runbook) table so docs, recipes ([`mcp-local-recipes.md`](mcp-local-recipes.md)), and `pnpm mcp:local-report` stay consistent. Cursor merges by **id**.

### Filesystem MCP

| Field | Policy |
|-------|--------|
| **Purpose** | Allowlisted read/write (or read-only, depending on server) under explicit directories—e.g. repo root only, or `docs/` + `src/`—to reduce redundant file tool round-trips. |
| **Baseline?** | **No.** Too machine-specific and easy to over-scope. |
| **Auth / secrets** | None in config if using community **stdio** server; path allowlist **is** the security control. |
| **Risk** | **High-trust:** wrong allowlist (`C:\Users\...` home, cloud sync folders) exposes personal files. Writable roots enable destructive edits outside git discipline. |
| **Enable when** | You need fast bulk reads and accept a **tight** directory list (prefer repo root only). |
| **Keep disabled when** | Default daily coding; unclear allowlist; repo work fits normal editor tools; or you cannot bound paths. |

**Canonical server id:** `filesystem`.  
**Implementation note:** Common pattern is `@modelcontextprotocol/server-filesystem` with one or more **absolute** roots passed as args—use **your** clone path locally. See [`mcp-local-recipes.md`](mcp-local-recipes.md) Recipe 5.

### Memory MCP

| Field | Policy |
|-------|--------|
| **Purpose** | Persistent cross-session notes/preferences for the agent (vendor-specific “memory” servers). |
| **Baseline?** | **No.** Behavior and storage location vary by product; not portable across clones. |
| **Auth / secrets** | Often none; some vendors use cloud sync—read their privacy model before enabling. |
| **Risk** | **Medium–high:** stale or wrong “facts” leak across tasks; may store snippets you did not intend to retain. |
| **Enable when** | Long-running project context is worth the risk and you review/clear memory periodically. |
| **Keep disabled when** | Security-sensitive work; you need reproducible agent behavior from repo state alone; or vendor is unclear. |

**Canonical server id:** `memory`.  
Recipe: [`mcp-local-recipes.md`](mcp-local-recipes.md) Recipe 6.

### SQLite MCP

| Field | Policy |
|-------|--------|
| **Purpose** | Ad-hoc SQL against a SQLite file (debugging, local analytics). |
| **Baseline?** | **No.** Paths are machine-specific; easy to point at the **wrong** database. |
| **Auth / secrets** | None for file-based SQLite; **data inside the DB** may include user content in dev. |
| **Risk** | **High-trust:** InterviewForge app DB can hold session/transcript data in dev builds ([`spec.md`](spec.md) — no app secrets in DB, but **user content** may exist). Writes can corrupt migrations or tests. |
| **Enable when** | Disposable dev DB only; you accept read-only or tightly scoped queries; not on shared “real user” copies. |
| **Keep disabled when** | You are unsure which file is open; CI parity matters; use `pnpm` + migrations + tests instead. |

**Canonical server id:** `sqlite-dev`.  
Recipe: [`mcp-local-recipes.md`](mcp-local-recipes.md) Recipe 7.

### Obsidian MCP

| Field | Policy |
|-------|--------|
| **Purpose** | Read/search Obsidian vault notes from the agent (community or vendor servers). |
| **Baseline?** | **No.** Vaults are personal/process; [`obsidian-vault.md`](obsidian-vault.md) states git is canonical for executable truth. |
| **Auth / secrets** | Usually path-based; vault may contain **private** notes. |
| **Risk** | **High** if vault has sensitive drafts, client names, or credentials (vault should never hold keys—policy—but notes can still be sensitive). |
| **Enable when** | You explicitly want agent access to **non-sensitive** process notes and use a **dedicated** vault path. |
| **Keep disabled when** | Vault mixes sensitive and repo work; or promotion workflow is enough ([`obsidian-vault.md`](obsidian-vault.md)). |

**Canonical server id:** `obsidian`.  
Recipe: [`mcp-local-recipes.md`](mcp-local-recipes.md) Recipe 8.

### Sentry MCP (admin / triage — not runtime)

| Field | Policy |
|-------|--------|
| **Purpose** | Optional **workstation** integration to query issues/releases via Sentry **API** (if your stack provides an MCP). Distinct from **application** Sentry capture ([`sentry.md`](sentry.md), [`runtime-observability.md`](runtime-observability.md)). |
| **Baseline?** | **No.** Requires org tokens; scope creep risk. |
| **Auth / secrets** | **`SENTRY_AUTH_TOKEN`** (or vendor equivalent) — **local env or Cursor secrets only**; same class of secret as CLI in [`sentry.md`](sentry.md). Never commit. |
| **Risk** | **High-trust:** token may allow org-wide issue visibility; do not confuse with `SENTRY_DSN` / `VITE_SENTRY_DSN` used by the **app**. |
| **Enable when** | You triage production issues from the IDE and accept token handling discipline. |
| **Keep disabled when** | You do not need API-style Sentry from the agent; use Sentry web UI instead. |

**Invariant:** **Runtime** observability stays **out** of committed MCP baseline. Sentry **MCP** is an optional **admin** surface, not a substitute for app instrumentation.

**Canonical server id:** `sentry-workstation` (distinct from app `SENTRY_DSN` / `VITE_SENTRY_DSN`).  
Recipe: [`mcp-local-recipes.md`](mcp-local-recipes.md) Recipe 9.

---

## Committed baseline (versioned)

File: **`.cursor/mcp.json`**.

| Server id | Configuration | Purpose |
|-----------|---------------|---------|
| `context7` | `npx` + `-y @upstash/context7-mcp@latest` | Library/framework docs. |
| `github` | `npx` + `-y @modelcontextprotocol/server-github` | Issues/PRs (**PAT local**). |
| `linear` | URL `https://mcp.linear.app/mcp` | Linear; OAuth in Cursor. |
| `playwright` | `npx` + `-y @playwright/mcp@latest` | Browser automation for agent. |

**Invariant:** committed file must remain **free of `env` blocks** and **free of machine-specific paths** (`pnpm mcp:precheck` enforces the former).

Changing the baseline requires updating **`mcp.json`**, **this document**, and **`ai-rules-base.md` §9**.

---

## Local-only configuration

- **Path:** `.cursor/mcp.local.json` — **gitignored**.  
- **Use for:** GitHub PAT, Filesystem roots, Memory/SQLite/Obsidian/Sentry MCP, per-id overrides.  
- **Start from:** [`.cursor/mcp.local.example.json`](../.cursor/mcp.local.example.json) (GitHub) + optional [`.cursor/mcp.local.extended.example.json`](../.cursor/mcp.local.extended.example.json) + [`mcp-local-recipes.md`](mcp-local-recipes.md).

---

## Onboarding (tiers — minimize noise)

| Tier | Goal | You do (developer) | Repo already provides |
|------|------|--------------------|------------------------|
| **0** | Clone works without MCP | Nothing | Baseline `mcp.json` |
| **1** | Tooling sanity | Install Node (`.nvmrc` / `engines`); `pnpm mcp:precheck`; optional `pnpm mcp:local-report` after local file exists | Precheck + docs |
| **2** | GitHub from agent | PAT + Recipe 1 / env | Example + recipes |
| **3** | Linear from agent | OAuth in Cursor | Baseline URL |
| **4** | Browser automation | Enable Playwright MCP when needed | Baseline entry |
| **5+** | Extended MCP | Add **only** what § Extended workstation describes; keep disabled by default | Recipes 5–9 |

**Recommended default:** Tiers 1–2 for daily dev; Tier 3 if Linear; Tier 4 only for UI work; Tiers 5+ only with explicit allowlists and review.

---

## Safe usage rules

1. **App secrets** (LiteLLM, Deepgram, etc.): app settings + OS store per [`spec.md`](spec.md) — **not** MCP config.  
2. **Verification:** MCP does **not** replace **`pnpm verify`**, **`pnpm smoke`**, or [`runtime-bringup.md`](runtime-bringup.md).  
3. **Langfuse:** remains **runtime-only** — not an MCP dependency ([`langfuse.md`](langfuse.md)).  
4. **Exfiltration:** Do not add servers that send repo contents to unreviewed third parties without project decision and doc update.  
5. **Playwright:** treat as full browser capability.  
6. **Tokens:** never commit `mcp.local.json`; rotate on leak suspicion.

---

## Per-server notes (baseline)

### Context7

- Startup: `npx` + restart Cursor after Node changes.  
- Use for libraries you touch (Solid, Tauri, Vite).

### GitHub

- PAT: [`mcp-local-recipes.md`](mcp-local-recipes.md).  
- Do not paste PATs into chat.

### Linear

- OAuth in Cursor; no repo secrets.

### Playwright

- First run may download via `npx`; disable when idle.

---

## Not in committed baseline (summary)

| System | Role |
|--------|------|
| **Langfuse** | Runtime LLM observability only — **not** MCP. |
| **Extended MCP** (Filesystem, Memory, SQLite, Obsidian, Sentry API) | Documented above — **local-only / optional** unless future ADR promotes one. |

Workflow commands (Promptfoo, CI, etc.) are **not** MCP servers unless explicitly added with full doc updates.

---

## Adding or promoting a server (checklist)

1. If **baseline**: edit [`.cursor/mcp.json`](../.cursor/mcp.json) — **no `env`**, no secrets.  
2. Update **policy matrix / class** in this file.  
3. Update [`ai-rules-base.md`](ai-rules-base.md) §9.  
4. If **local-first**: add recipe to [`mcp-local-recipes.md`](mcp-local-recipes.md).  
5. Confirm no secrets or machine paths committed.

---

## Troubleshooting

| Symptom | Check |
|---------|--------|
| Server missing | MCP UI; repo root; restart Cursor ([Cursor docs](https://cursor.com/docs)). |
| `npx` errors | Node; proxy; run command in PowerShell. |
| GitHub 401/403 | PAT; scopes; Recipe 1. |
| Linear fails | OAuth; workspace access. |
| Playwright hangs | Network; disable if unused. |
| Precheck fails on `env` in baseline | Remove `env` from `mcp.json`; use `mcp.local.json`. |

## What still requires a human (cannot be scripted from the repo)

- Installing/upgrading **Node** / OS toolchain.  
- **Cursor:** enabling servers, OAuth, trusting tools.  
- **Creating/storing** PATs and org tokens.  
- **Choosing** allowlisted paths for Filesystem / SQLite / Obsidian MCP.  
- **Network/proxy** policy.

### What the repo (and AI) can prepare vs what it cannot

| Prepared safely in git / scripts | Not automatable from the repo |
|----------------------------------|-------------------------------|
| `.cursor/mcp.json` baseline, example json, recipes, `pnpm mcp:precheck` | Logging into GitHub/Linear/Sentry vendors |
| `pnpm mcp:local-sanity` placeholder warnings | Pasting real tokens into `mcp.local.json` |
| Documentation of canonical server ids | Deciding trust boundaries for Playwright / filesystem roots |
| `pnpm operator:readiness` JSON structure | Confirming MCP tools work in **your** Cursor build |

**Rule:** Any step that needs **your** credentials, **your** machine paths, or **your** org approval stays **human-only**; scripts only surface gaps.

---

## Scaling the workstation (without scope creep)

- Prefer **few** servers with clear roles.  
- Extended servers stay in **`mcp.local.json`** until a deliberate baseline promotion.  
- **Document** every baseline id in this file.

---

## What MCP is not

- Not a substitute for **`pnpm verify`**, **`pnpm tauri dev`**, or [`runtime-bringup.md`](runtime-bringup.md).  
- Not a channel for **app** runtime secrets.  
- Not a reason to skip **git** as source of truth for prompts, contracts, and tasks.

---

## Related docs

- Canonical: [`ai-rules-base.md`](ai-rules-base.md) §9  
- Runtime vs MCP: [`runtime-observability.md`](runtime-observability.md)  
- Recipes: [`mcp-local-recipes.md`](mcp-local-recipes.md)  
- Sentry (app + CLI tokens): [`sentry.md`](sentry.md)  
- Obsidian vault: [`obsidian-vault.md`](obsidian-vault.md)  
- Preflight: [`preflight-checklist.md`](preflight-checklist.md)  
- Stack: [`setup-stack.md`](setup-stack.md) §4  
