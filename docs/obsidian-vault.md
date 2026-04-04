# Obsidian vault (process layer)

## Authority

| Layer | Role |
|-------|------|
| **Git repo** (`docs/`, `prompts/`, `fixtures/`, tests, CI configs) | **Canonical** executable, spec, prompt text, contracts, tasks, benchmarks that the team ships and reviews in PRs. |
| **`Interviewforge-obsidian/`** | **Draft / thinking / process** — same starter layout for every clone; not authoritative for behavior. |

**Rule:** If it changes how the product is built, tested, specified, or which prompt text ships, it **must** land in the repo. Obsidian holds narrative, exploration, and personal drafting until promotion.

Sensitive content: do not commit secrets, API keys, or identifiable client/employer data. For notes that must never be shared, use a vault **outside** this repo path or a personal copy.

---

## Open the vault

Point Obsidian at:

`Interviewforge-obsidian/`

(relative to your clone root).

**Templates:** Core plugin **Templates** enabled; folder `Templates` (see `Interviewforge-obsidian/.obsidian/templates.json`). Command palette → **Insert template**.

Entry note: `Interviewforge-obsidian/Start here.md`.

---

## Folder map

| Folder | Vault use | Promote into repo (canonical) |
|--------|-----------|-------------------------------|
| `00 Inbox/` | Quick captures | Nothing permanent — triage then move/delete |
| `01 Product/` | Positioning, scope drafts | `docs/spec.md`, `docs/copy-sheet.md`, README bullets |
| `02 Architecture/` | ADRs-in-draft, tradeoffs | `docs/*.md`, `docs/implementation-plan.md`, optional `docs/adr-*.md` |
| `03 Prompts/` | Experiment logs, **not** shipped text | `prompts/*.md`, `docs/prompt-pack.md`, `docs/prompt-output-contract.md`, Promptfoo configs |
| `04 Story Cards/` | STAR drafts | **App DB** (default); `fixtures/` only if team adds scrubbed examples in PR |
| `05 Benchmarks/` | Per-run logs | `docs/benchmarks.md` **Results log** (aggregated, honest labels) |
| `06 Sessions/` | Dev / test session logs | `docs/tasks.md`, PR body, durable `docs/*` if needed |
| `07 Releases/` | Changelog / RC drafts | `README.md`, `docs/*`, `docs/smoke-checks.md` if process changes |

---

## Templates (decision-complete set)

All under `Interviewforge-obsidian/Templates/`. Index: [`Interviewforge-obsidian/Templates/README.md`](../Interviewforge-obsidian/Templates/README.md).

| Workflow | Template file |
|----------|----------------|
| Story Card (STAR) | `TPL Story Card.md` |
| ADR | `TPL ADR.md` |
| Session log | `TPL Session.md` |
| Release note (draft) | `TPL Release draft.md` |
| Benchmark report (one run) | `TPL Benchmark run.md` |
| New prompt scaffold | `TPL Prompt file.md` |
| Prompt experiment log | `TPL Prompt iteration.md` |
| Inbox triage | `TPL Inbox triage.md` |

---

## Promotion matrix (vault → git)

Use this table when deciding **where the canonical file lives**.

| If the durable artifact is… | Canonical path | Vault may keep… |
|----------------------------|----------------|-----------------|
| Product spec / UX truth | `docs/spec.md`, `docs/copy-sheet.md` | Link + scratch history |
| Architecture / decision | `docs/*.md`, `docs/implementation-plan.md` | ADR draft until accepted |
| **Shipped** prompt markdown | `prompts/*.md` | Iteration log; **not** a second copy of the same text |
| Prompt packaging docs | `docs/prompt-pack.md`, `docs/prompt-output-contract.md` | Notes only |
| Eval / contract automation | `promptfooconfig*.yaml`, `fixtures/` | Observations |
| Task / milestone state | `docs/tasks.md` | Session narrative |
| Measured benchmark rows | `docs/benchmarks.md` Results log | Raw run notes |
| Release / verification process | `README.md`, `docs/smoke-checks.md` | Draft changelog |
| Story content for the app | SQLite via app UI | Draft STAR until entered |
| IPC contracts, parser rules, Rust/TS source | repo source files | Never authoritative from vault |

### What never promotes from vault alone

- Passing CI, code review, or “done” status without a **git** change.
- Secrets and credentials (use env + Windows Credential Manager per spec).
- Full prompt text that **only** exists in Obsidian while `prompts/*.md` is stale — that is **drift**; fix by editing git.

### Promotion checklist (enforceable)

1. Edit or add the **canonical** file under `docs/` or `prompts/` (or tests/fixtures) in your editor / PR.
2. Run the relevant checks (`pnpm prompt:check`, `pnpm promptfoo:eval`, `pnpm smoke`, etc. per change).
3. In the vault note, add one line: `Promoted: <path> @ <optional commit>` or delete the draft to avoid two truths.

---

## Vault → repo workflow (explicit)

```text
Draft in Obsidian → stabilize → copy/apply to git path → run repo checks → PR
                      ↑______________________________|
                           single source after merge
```

- **Draft:** fast, narrative, links, checklists in vault.
- **Canonical:** diffable, reviewed, CI-covered artifacts in git.
- **After merge:** vault note is optional archive; do not maintain conflicting wording in both places.

---

## Optional Obsidian plugins and MCP (not required)

Ordinary development **does not** require plugins beyond core Templates.

| Tooling | Role | Policy |
|---------|------|--------|
| **Dataview** | Query notes (e.g. list open ADR drafts) | Optional; queries **vault only** — never replace `docs/tasks.md` as backlog truth. |
| **Smart Connections** | Semantic links between notes | Optional; same rule — process aid, not spec. |
| **Obsidian MCP** | Agent reads vault from Cursor | **Local-only**, high trust; see [`mcp-setup.md`](mcp-setup.md) § Obsidian MCP and [`mcp-local-recipes.md`](mcp-local-recipes.md) Recipe 8. Git remains canonical for prompts and contracts. |

If you adopt Dataview, prefer queries that surface **links** to repo paths (`docs/…`) rather than duplicating spec text inside vault notes.

---

## Week-to-week usage (lightweight)

1. **Start:** Inbox capture or **TPL Session** in `06 Sessions/`.
2. **Product / architecture:** `01` / `02` + **TPL ADR**; merge into `docs/` when decided.
3. **Prompts:** **TPL Prompt file** or **TPL Prompt iteration** → then `prompts/*.md` in git; see [`promptfoo-suites.md`](promptfoo-suites.md).
4. **Benchmarks:** **TPL Benchmark run** → summarize into [`benchmarks.md`](benchmarks.md) with correct **target / measured / pending verification** labels.
5. **Releases:** **TPL Release draft** → `README.md` / `docs/`; use [`smoke-checks.md`](smoke-checks.md) and optional `pnpm promptfoo:eval:rc` per [`promptfoo-suites.md`](promptfoo-suites.md).

---

## Related repo docs

- Vault README: [`Interviewforge-obsidian/README.md`](../Interviewforge-obsidian/README.md)
- Tasks: [`tasks.md`](tasks.md)
- Verification: [`smoke-checks.md`](smoke-checks.md), [`verification-lanes.md`](verification-lanes.md)
- Prompts: [`prompt-pack.md`](prompt-pack.md), [`prompt-output-contract.md`](prompt-output-contract.md), [`promptfoo.md`](promptfoo.md), [`promptfoo-suites.md`](promptfoo-suites.md)
- Benchmarks: [`benchmarks.md`](benchmarks.md)
- Langfuse / observability: [`langfuse.md`](langfuse.md), [`runtime-observability.md`](runtime-observability.md)
- MCP: [`mcp-setup.md`](mcp-setup.md)
