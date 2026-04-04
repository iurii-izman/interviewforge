# InterviewForge Obsidian vault

Committed **starter** vault: drafts, thinking, and session logs. **Canonical engineering truth** is only in the git repo root (`docs/`, `prompts/`, `fixtures/`, tests, CI configs).

## Read first

- **Policy + promotion matrix:** [`docs/obsidian-vault.md`](../docs/obsidian-vault.md)

## Daily loop (short)

1. Capture → `00 Inbox/` or **TPL Inbox triage**.
2. Work from **TPL Session** in `06 Sessions/` during a focused block.
3. When text is stable → **edit the repo file** (`docs/…`, `prompts/…`) in your editor; use the vault note as scratch or link back with `Promoted: docs/…`.
4. Never treat this vault as authority for IPC contracts, CI commands, or shipped prompt files.

## Templates

See [`Templates/README.md`](Templates/README.md). Minimum set for engineering OS:

- **Session log**, **ADR**, **Story Card**, **Release note**, **Benchmark report**, **Prompt file** + **Prompt iteration**.

## Optional tooling (not required)

Dataview, Smart Connections, or Obsidian MCP are **optional**. See [`docs/obsidian-vault.md`](../docs/obsidian-vault.md) § Optional Obsidian plugins and MCP.

## Private or sensitive notes

Do not commit secrets, keys, or identifiable client data. For notes that must stay off the shared repo, use a **separate** vault path outside the clone or a personal copy of this tree.
