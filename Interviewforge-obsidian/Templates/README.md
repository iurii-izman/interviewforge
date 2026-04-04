# Templates

In Obsidian: **Settings → Core plugins → Templates** on; **Template folder location** = `Templates` (see `.obsidian/templates.json`). Insert via command palette: **Insert template**.

Names use the `TPL` prefix so they sort together. After insert, move or rename the note into the right folder (`00 Inbox` … `07 Releases`).

| Template | Use | Primary promotion target |
|----------|-----|----------------------------|
| `TPL Inbox triage.md` | Route raw captures | Per-row paths in doc |
| `TPL Session.md` | Dev / test session log | `docs/tasks.md`, `docs/*.md`, PR |
| `TPL ADR.md` | Architecture decision draft | `docs/adr-*.md` or `implementation-plan.md` |
| `TPL Story Card.md` | STAR draft before app | App DB; fixtures only if agreed |
| `TPL Prompt file.md` | New prompt scaffold | `prompts/*.md` |
| `TPL Prompt iteration.md` | Experiment log | `prompts/*.md`, Promptfoo, contract docs |
| `TPL Benchmark run.md` | One measurement run | `docs/benchmarks.md` Results log |
| `TPL Release draft.md` | Changelog / RC checklist | `README.md`, `docs/` |

Full rules: [`docs/obsidian-vault.md`](../../docs/obsidian-vault.md).
