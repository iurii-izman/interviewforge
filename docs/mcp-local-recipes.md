# MCP local override recipes (copy-paste)

**Canonical guide:** [`mcp-setup.md`](mcp-setup.md) — baseline vs **extended** workstation MCP, class policy, risk.  
**Gitignored target:** `.cursor/mcp.local.json` (start from [`.cursor/mcp.local.example.json`](../.cursor/mcp.local.example.json) for GitHub only; optional **all-extended template:** [`.cursor/mcp.local.extended.example.json`](../.cursor/mcp.local.extended.example.json)).

Cursor **merges** [`.cursor/mcp.json`](../.cursor/mcp.json) with `.cursor/mcp.local.json` by **server id**. Exact merge rules depend on Cursor version; use MCP UI if JSON merge surprises you.

**Canonical extended server ids** (use these names in `mcp.local.json` so docs, recipes, and reports stay aligned):

| Server id | Recipe |
|-----------|--------|
| `filesystem` | Recipe 5 |
| `memory` | Recipe 6 |
| `sqlite-dev` | Recipe 7 |
| `obsidian` | Recipe 8 |
| `sentry-workstation` | Recipe 9 |

**Never commit** `.cursor/mcp.local.json`. **Never paste** real tokens into chat or issues. Replace every `...` / placeholder path with **your** machine values.

---

## Combining recipes

Merge multiple `mcpServers` entries into **one** JSON object under a single `"mcpServers"` key. Example: GitHub (Recipe 1) + filesystem (Recipe 5) in the same file.

### Merged example (placeholders only — safe to commit as documentation)

Use this shape in `.cursor/mcp.local.json` after replacing every placeholder; do **not** commit the filled file.

```json
{
  "mcpServers": {
    "github": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-github"],
      "env": {
        "GITHUB_PERSONAL_ACCESS_TOKEN": "YOUR_GITHUB_PAT"
      }
    },
    "filesystem": {
      "command": "npx",
      "args": [
        "-y",
        "@modelcontextprotocol/server-filesystem",
        "REPLACE_WITH_ABSOLUTE_REPO_ROOT"
      ]
    }
  }
}
```

Run `pnpm mcp:local-sanity` after editing to catch leftover `REPLACE_*` / default PAT strings.

---

## Recipe 1 — GitHub PAT (minimal)

Use when GitHub MCP needs a token and does not see your environment.

**Create a PAT:** [Managing personal access tokens (GitHub Docs)](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens).

1. Copy [`.cursor/mcp.local.example.json`](../.cursor/mcp.local.example.json) to `.cursor/mcp.local.json`.
2. Replace `YOUR_GITHUB_PAT` with your PAT (minimal scopes per org policy).
3. Restart Cursor / reload MCP.

```json
{
  "mcpServers": {
    "github": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-github"],
      "env": {
        "GITHUB_PERSONAL_ACCESS_TOKEN": "YOUR_GITHUB_PAT"
      }
    }
  }
}
```

---

## Recipe 2 — GitHub PAT via environment (no token in JSON)

If `GITHUB_PERSONAL_ACCESS_TOKEN` is already set for processes Cursor spawns, you may omit Recipe 1. If auth fails, use Recipe 1.

---

## Recipe 3 — Experimental stdio server (local only)

Add a **new** server id not in `mcp.json`. Promoting the same id to baseline requires [`mcp-setup.md`](mcp-setup.md) checklist + human approval.

```json
{
  "mcpServers": {
    "your-server-id": {
      "command": "npx",
      "args": ["-y", "package-name@latest"]
    }
  }
}
```

---

## Recipe 4 — Remote URL server (local experiment)

Vendor must document MCP over HTTPS/SSE. **Do not** embed API keys in committed configs.

```json
{
  "mcpServers": {
    "vendor-remote": {
      "url": "https://example.invalid/mcp"
    }
  }
}
```

---

## Recipe 5 — Filesystem MCP (allowlisted roots)

**Class:** dangerous / high-trust — see [`mcp-setup.md`](mcp-setup.md) § Filesystem MCP.

Official reference implementation (verify current args in upstream README): `@modelcontextprotocol/server-filesystem`. Extra args are typically **one or more absolute directory roots** the server may access.

1. Choose **only** directories you accept exposing (prefer **single repo root** — your clone path).  
2. Do **not** use home directory, cloud-synced folders, or multiple unrelated trees without a reason.  
3. Use the canonical server id **`filesystem`** so it does not collide with baseline ids.

```json
{
  "mcpServers": {
    "filesystem": {
      "command": "npx",
      "args": [
        "-y",
        "@modelcontextprotocol/server-filesystem",
        "REPLACE_WITH_ABSOLUTE_REPO_ROOT"
      ]
    }
  }
}
```

Replace `REPLACE_WITH_ABSOLUTE_REPO_ROOT` with your real absolute path locally (e.g. Windows `D:\work\interviewforge` or WSL path if applicable). Forward slashes often work in Node tooling. **Never** commit the filled path to git inside tracked files — keep it in `.cursor/mcp.local.json` only.

---

## Recipe 6 — Memory MCP (vendor-specific)

**Class:** optional / medium–high trust — see [`mcp-setup.md`](mcp-setup.md) § Memory MCP.

There is **no** single standard package name across products. Some Cursor builds ship a built-in “Memory” integration; others use community servers.

**Steps:**

1. Read **your** Cursor / vendor docs for the supported Memory MCP and config shape.  
2. Add **only** that config under `mcpServers` in `.cursor/mcp.local.json` using the canonical id **`memory`** (one `memory` entry; adjust `command` / `args` per vendor).  
3. Periodically review or clear stored memory if content is sensitive.

Do **not** paste memory dumps into issues or commits.

```json
{
  "mcpServers": {
    "memory": {
      "command": "npx",
      "args": ["-y", "REPLACE_WITH_VENDOR_MEMORY_MCP_PACKAGE"]
    }
  }
}
```

---

## Recipe 7 — SQLite MCP (dev database only)

**Class:** dangerous / high-trust — see [`mcp-setup.md`](mcp-setup.md) § SQLite MCP.

Community servers differ. Before enabling:

1. Identify the **exact** SQLite file (dev build only). Never point at a copy that contains **real user** interview data you must protect.  
2. Prefer **read-only** modes if the server supports them.  
3. Read the chosen package’s README for args (database path, mode).

**Do not** commit the path to a personal machine in the repo—only in `mcp.local.json`.

Example **shape** (fictional package name — replace after you pick a server):

```json
{
  "mcpServers": {
    "sqlite-dev": {
      "command": "npx",
      "args": [
        "-y",
        "REPLACE_WITH_PACKAGE_FROM_VENDOR_README",
        "--database",
        "C:\\Users\\YOU\\AppData\\Local\\com.interviewforge.app\\REPLACE_DEV_DB.sqlite"
      ]
    }
  }
}
```

Confirm the real path and flags from the server you install. Wrong file = data loss or leak.

---

## Recipe 8 — Obsidian MCP (vault path local)

**Class:** high trust for private notes — see [`mcp-setup.md`](mcp-setup.md) § Obsidian MCP and [`obsidian-vault.md`](obsidian-vault.md).

1. Pick a **community or vendor** Obsidian MCP package and read its README.  
2. Configure **only** the vault path you want readable (often `...\Interviewforge-obsidian` or a **private** vault).  
3. Assume notes may contain sensitive drafts—disable when not needed.

```json
{
  "mcpServers": {
    "obsidian": {
      "command": "npx",
      "args": [
        "-y",
        "REPLACE_WITH_OBSIDIAN_MCP_PACKAGE",
        "C:\\Dev\\interviewforge\\Interviewforge-obsidian"
      ]
    }
  }
}
```

Replace package name and path per the server’s documented interface (some use env vars instead of args).

---

## Recipe 9 — Sentry MCP (org API / triage, not app DSN)

**Class:** dangerous / high-trust — see [`mcp-setup.md`](mcp-setup.md) § Sentry MCP and [`sentry.md`](sentry.md).

This is **not** `SENTRY_DSN` / `VITE_SENTRY_DSN` (those are for **app runtime**). This uses **API-style** credentials such as `SENTRY_AUTH_TOKEN` for CLI or MCP integrations.

1. Create a token with **minimal org scopes** per Sentry docs.  
2. Provide it via **environment** (preferred) or Cursor secret UI—**not** committed JSON if avoidable. If you must use `env` in `mcp.local.json`, keep the file gitignored and never commit.

Use the canonical server id **`sentry-workstation`** so it is distinct from runtime DSN config and matches repo docs.

```json
{
  "mcpServers": {
    "sentry-workstation": {
      "command": "npx",
      "args": ["-y", "REPLACE_WITH_SENTRY_MCP_OR_VENDOR_PACKAGE"],
      "env": {
        "SENTRY_AUTH_TOKEN": "YOUR_TOKEN",
        "SENTRY_ORG": "your-org-slug",
        "SENTRY_PROJECT": "your-project-slug"
      }
    }
  }
}
```

Replace package name with whatever your chosen Sentry MCP actually requires; some integrations use remote `url` instead of `npx`. **Never** commit this block with real values.
