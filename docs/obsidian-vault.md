# Obsidian vault (process layer)

## What this is

The folder `Interviewforge-obsidian/` is a **committed starter vault**: same skeleton and templates for everyone who clones the repo. Obsidian is the **draft / thinking / process** surface. The **git repo** (`docs/`, `prompts/`, `fixtures/`, tasks, eval configs) remains the **executable, reviewable source of truth**.

There is no contradiction with “keep sensitive notes local”:

- **In git:** structure, templates, short folder READMEs, and non-sensitive workflow guidance.
- **Local-only when needed:** copy the vault elsewhere, or keep private notes outside git; do not commit secrets, keys, or customer data into the starter vault.

## Open the vault

Point Obsidian at:

`C:\Dev\interviewforge\Interviewforge-obsidian`

(Or the same path relative to your clone.)

**Templates:** Core plugin “Templates” is enabled. Set **Template folder location** to `Templates` if Obsidian does not pick it up automatically (see `Interviewforge-obsidian/.obsidian/templates.json`).

## Folder map

| Folder | Use in Obsidian | Promote into repo as |
|--------|-----------------|------------------------|
| `00 Inbox/` | Quick captures, untriaged | Nothing permanent — sort into folders or delete |
| `01 Product/` | Positioning, scope drafts, stakeholder notes | `docs/spec.md`, `docs/copy-sheet.md`, README bullets (when decided) |
| `02 Architecture/` | ADRs-in-draft, tradeoff sketches | `docs/*.md` (e.g. new ADR-style doc), `docs/implementation-plan.md` updates |
| `03 Prompts/` | Iteration log, eval observations, “why we changed tone” | `prompts/*.md`, `docs/prompt-pack.md`, `docs/prompt-output-contract.md`, Promptfoo configs |
| `04 Story Cards/` | STAR drafts, wording experiments | App DB / user data paths — not auto-synced to repo; optional fixtures only if explicitly chosen |
| `05 Benchmarks/` | Per-run logs, raw timings, machine notes | `docs/benchmarks.md` **Results log** (aggregated, no secrets) |
| `06 Sessions/` | Dev work logs, manual test sessions, debugging | `docs/tasks.md` checkboxes, PR description, incident notes in `docs/` if durable |
| `07 Releases/` | Changelog drafts, RC checklists | `docs/smoke-checks.md` / release notes in README or `docs/` when finalized |

## Promotion rules (vault → git)

1. **Default:** If it changes how the product is built, tested, or specified, it **must** land in the repo — not only in Obsidian.
2. **Draft in Obsidian first** for narrative and exploration; **promote** by editing or adding the canonical file under `docs/` or `prompts/` (and eval fixtures if behavior changes).
3. **After promotion:** Optionally keep the Obsidian note with a link to the merged path (e.g. `docs/spec.md §…`) or archive/delete to avoid two competing truths.
4. **Never** treat Obsidian as authoritative for: IPC contracts, parser behavior, prompt file text that ships in the app, CI commands, or task completion — those live in git.

## Week-to-week usage (lightweight)

1. **Start of work:** New capture in `00 Inbox/` or a dated note in `06 Sessions/` from **TPL Session**.
2. **Product/architecture:** Shape ideas in `01 Product/` / `02 Architecture/`; when stable, patch `docs/spec.md` or add an ADR under `docs/`.
3. **Prompts:** Log experiments in `03 Prompts/` (**TPL Prompt iteration**); merge text into `prompts/` and run `pnpm prompt:check` / `pnpm promptfoo:eval` as needed.
4. **Benchmarks:** Log runs in `05 Benchmarks/` (**TPL Benchmark run**); copy summarized **measured** rows into `docs/benchmarks.md`.
5. **Releases:** Draft in `07 Releases/` (**TPL Release draft**); ship user-facing summary via README / release notes in git when you tag or announce.

## What stays out of Obsidian

- Anything that must be diffed in PRs as the single source (put it in `docs/` or `prompts/` directly).
- Secrets and credentials (use env + Credential Manager; never vault notes for keys).

## Related repo docs

- Task backlog: [`docs/tasks.md`](tasks.md)
- Verification: [`docs/smoke-checks.md`](smoke-checks.md), [`docs/verification-lanes.md`](verification-lanes.md)
- Prompts: [`docs/prompt-pack.md`](prompt-pack.md)
- Benchmarks policy: [`docs/benchmarks.md`](benchmarks.md)
- Vault usage (short): [`Interviewforge-obsidian/README.md`](../Interviewforge-obsidian/README.md)

The following cursor rule files are relevant to the files you just read:

- c:\Dev\interviewforge\.cursor\rules\prompts-and-evals.mdc
See `docs/ai-rules-base.md` §6 (prompts) for canonical policy.

Prompts are versioned artifacts.
Keep live mode outputs short and structured.
Prefer grounded user context over generic advice.
Do not invent metrics, achievements or facts.
Preserve stable output contracts for TYPE, ANSWER and ADVICE.
When prompt behavior changes, update fixtures or evaluation notes.

Consider these rules if they affect your changes.
