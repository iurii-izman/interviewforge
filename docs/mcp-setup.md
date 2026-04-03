# MCP Setup Plan

## What should use MCP

Use MCP for:

- `Context7`
- `GitHub`
- `Linear`
- `Playwright`

These improve coding and repo workflow directly inside Cursor.

## What should NOT use MCP right now

Do not force MCP for:

- `Langfuse`
- `Sentry`
- `Obsidian`

Reason:

- `Langfuse` belongs in the LLM/runtime path, not in coding-agent context plumbing
- `Sentry` belongs in runtime monitoring, not in MCP for Cursor
- `Obsidian` is better as a structured local vault/process asset than as a tool server

## Current repo MCP files

- committed baseline: `.cursor/mcp.json`
- local override path: `.cursor/mcp.local.json` (ignored by git)

## Recommended operational model

### Context7

Use for current docs lookup during implementation.

If Cursor shows an error:

- verify `npx` works
- restart Cursor after Node/pnpm changes
- re-add the server in the Cursor MCP UI if needed

### GitHub

The GitHub MCP server typically needs a token in local env.

Recommended local-only config:

- put token wiring in `.cursor/mcp.local.json`
- do not commit local auth material

### Linear

Use the remote MCP path with OAuth via Cursor UI.

This is already the cleanest setup path.

### Playwright

Use for UI verification once the app shell is actively changing.

If Cursor shows an error:

- verify `npx @playwright/mcp@latest` can run locally
- re-open Cursor after install changes
- keep it enabled only when UI verification is part of the current task

## Recommended sequence

1. Fix GitHub MCP auth locally
2. Re-check Context7 startup locally
3. Re-check Playwright MCP locally
4. Keep Linear enabled

## Notes

MCP is not the whole AI stack.

Promptfoo, Langfuse, Sentry, Obsidian, just, mise, lefthook and CI are all part of the engineering system, but most of them should not be implemented as MCP servers.

