# Model and task scorecard (engineering process)

**Canonical product rules:** [`ai-rules-base.md`](ai-rules-base.md).  
**Delegation and escalation:** [`agent-delegation-policy.md`](agent-delegation-policy.md).

This document is the **routing table** for task type → agent role → model class → review expectation. It describes **process**, not which commercial model SKU to buy.

**InterviewForge app LLM aliases** (hint / classifier / deep think) and gateway contract: [`llm-routing.md`](llm-routing.md). **LiteLLM proxy / local / OpenRouter operator setup:** [`local-models.md`](local-models.md).

---

## Metrics workflow (weekly)

This scorecard routes **people and agents**; quality/speed/cost/reliability **signals** are defined in [`engineering-metrics.md`](engineering-metrics.md).

**Weekly ritual (optional but explicit):** [`weekly-benchmark-loop.md`](weekly-benchmark-loop.md) — smoke/verify, optional B02 row, `pnpm metrics:weekly` snapshot.

When reviewing the week: check whether **cost sensitivity** and **review requirement** columns above matched actual work (e.g. prompt edits → Promptfoo + contract review).

### Column definitions

| Column | Meaning |
|--------|---------|
| **Task type** | Taxonomy from `agent-delegation-policy.md` §2. |
| **Preferred agent role** | **Primary** (implementation owner) vs **Secondary** (review/validation). |
| **Preferred model class** | **Fast**: narrow edits, routine codegen. **Strong**: reasoning, security, architecture tradeoffs. **Long-context**: large reads (big diffs, many files) — still split work if outputs degrade. |
| **Fallback** | If the preferred class is unavailable: what to degrade to and what you give up. |
| **Cost sensitivity** | **Low** / **Medium** / **High** — prefer cheaper classes when Low; use Strong sparingly when High. |
| **Review requirement** | **Human**, **Secondary pass**, or **CI + checklist** minimum before merge. |

---

## Scorecard

| Task type | Preferred agent role | Preferred model class | Fallback | Cost sensitivity | Review requirement |
|-----------|----------------------|------------------------|----------|------------------|---------------------|
| Active feature coding | Primary | Fast → Strong if IPC/security-adjacent | Fast with smaller scopes per step | Medium | CI + checklist (`pnpm smoke` / `pnpm verify` as appropriate); Secondary optional |
| Review / validation | Secondary | Fast for diff-sized reviews; Strong for subtle logic | Fast with chunked files | Low–Medium | Human for merge; agent can prep notes |
| Architecture decisions | Secondary (draft) → Human (decide) | Strong | Fast: outline only, mark uncertainties | Medium–High | Human approval before implementation at scale |
| Git hygiene | Secondary (advise) or Human | Fast | Human | Low | Human for destructive ops |
| Docs (canonical `docs/`) | Primary if with feature; else Secondary | Fast | Fast | Low | Secondary if policy-affecting; Human if `ai-rules-base.md` |
| Prompt engineering | Primary (apply) + Secondary (review) | Strong for contract/risky tone; Fast for typos | Fast: no behavioral claims without eval | Medium | Secondary + `pnpm prompt:check` / Promptfoo paths; Human if contract changes |
| Security review | Secondary | Strong | Fast: checklist only, flag gaps | High | Human for capability/deps/secrets; see [`agent-delegation-policy.md`](agent-delegation-policy.md) §3.3–3.4 |
| Batch refactoring | Primary (execute) with Secondary plan | Long-context + Fast for mechanical steps | Chunked Fast passes | Medium–High | Secondary plan review + CI; Human if wide API break |

---

## Agent stack reminder

| Artifact | Role |
|----------|------|
| [`docs/ai-rules-base.md`](ai-rules-base.md) | Canonical product/governance |
| [`../AGENTS.md`](../AGENTS.md) | Short entry and commands |
| [`../CLAUDE.md`](../CLAUDE.md) | Secondary-agent onboarding |
| [`.cursor/rules/`](../.cursor/rules/) | Editor glob rules — aligned with `ai-rules-base.md` |
| [`agent-delegation-policy.md`](agent-delegation-policy.md) | Primary/secondary and escalation |
| [`mcp-setup.md`](mcp-setup.md) | MCP workstation: baseline vs local, extended servers |
| [`obsidian-vault.md`](obsidian-vault.md) | Vault vs git promotion; not canonical for shipped artifacts |
| [`local-models.md`](local-models.md) | LiteLLM operator layer: local-first, secrets, optional Ollama/OpenRouter |
| [`engineering-metrics.md`](engineering-metrics.md) | Quality / speed / cost / reliability pillars |
| [`weekly-benchmark-loop.md`](weekly-benchmark-loop.md) | Weekly aggregation ritual + `metrics:weekly` |
| [`workstation-hardening.md`](workstation-hardening.md) | Low-RAM Windows + Cargo `jobs` |

---

## Changing this document

When task types or routing change, update [`agent-delegation-policy.md`](agent-delegation-policy.md) in the same PR and mention the change in `ai-rules-base.md` policy stack if the doc set changes.
