# Local-first model infrastructure (engineering station)

This document is **operator / workstation** guidance for running a **LiteLLM proxy** and mapping **model aliases** to cloud, local, or aggregator upstreams. It does **not** change the InterviewForge app contract: the app still calls `POST {litellm_base_url}/v1/chat/completions` with three configurable alias strings (hint, classifier, deep think).

**App-side source of truth** (transport, defaults, call purposes): [`llm-routing.md`](llm-routing.md) — always align proxy `model_name` with what the app sends.

**Config template:** [`config/litellm/litellm_config.example.yaml`](../config/litellm/litellm_config.example.yaml)  
**Bring-up steps:** [`runtime-bringup.md`](runtime-bringup.md)

---

## Two layers (do not confuse)

| Layer | What it is | Source of truth |
|-------|------------|-------------------|
| **App runtime** | Tauri app → LiteLLM URL + three model strings + optional proxy bearer key in Credential Manager | `settings.json`, `litellm.rs`, [`llm-routing.md`](llm-routing.md) |
| **Engineering station (proxy)** | LiteLLM process: `model_list`, upstream keys in **env**, optional `master_key` | Your copied `litellm_config.yaml` + shell env — **never commit** |

Changing only `docs/local-models.md` or example yaml does **not** change app behavior until you edit **LiteLLM config** and/or **app settings**.

---

## Cloud vs local workloads (conceptual)

| Workload | Typical upstream | When |
|----------|------------------|------|
| **Classifier** | Small / fast / deterministic-friendly | Every Stage C call; prefer low latency and cost. |
| **Fast hint** | Medium | Frequent; balance quality and cost. |
| **Deep think** | Stronger | User-triggered; fewer calls; higher quality budget. |

**Local (Ollama, etc.):** suitable for **dev**, **offline**, or **cost-sensitive** experiments. Quality and latency vary by model; validate hint output still matches [`prompt-output-contract.md`](prompt-output-contract.md).

**Cloud:** default path in the example config (Anthropic via env).

---

## Model classes vs app purposes

Align **LiteLLM `model_name`** entries with the three app fields (or leave app defaults from `llm-routing.md`):

| App purpose | Settings field | Default alias (empty settings) | Operator intent |
|-------------|----------------|----------------------------------|-----------------|
| Fast hint | `defaultHintModel` | `claude-haiku-4-5-20251001` | **Cheap / fast** class |
| Classifier | `defaultClassifierModel` | `claude-haiku-4-5-20251001` | Same or **smaller** local model |
| Deep think | `defaultDeepThinkModel` | `claude-sonnet-4-6-20250514` | **Strong** class |

You may point hint + classifier at a **local** alias and deep think at **cloud** — all routing is in LiteLLM + app settings, no code fork.

---

## Fallback policy (operator)

The app implements **retries, timeouts, circuit breaker** against the **gateway** ([`litellm.rs`](../src-tauri/src/litellm.rs)) — not automatic “try OpenRouter if Anthropic fails.”

**Fallback options (pick explicitly):**

1. **LiteLLM router / fallbacks** — if you enable them in proxy config (see [LiteLLM routing docs](https://docs.litellm.ai/docs/routing)), the same app alias can fail over upstream. Document your choice outside the repo or in internal runbooks.
2. **Manual** — second alias in app settings when switching providers.
3. **Cost-sensitive** — use cheaper alias for hint/classifier; keep strong only for deep think.

Do not claim automatic cross-provider fallback unless you configured and tested it in LiteLLM.

---

## Secrets handling

| Secret | Where it belongs | Never |
|--------|------------------|--------|
| Upstream API keys (Anthropic, OpenRouter, etc.) | Environment of the **LiteLLM process** | App UI, `settings.json`, git |
| LiteLLM proxy `master_key` (optional) | LiteLLM config + app **Credential Manager** slot `litellm_api_key` | Committed yaml with real values |
| App `litellmBaseUrl` | `settings.json` (non-secret URL) | — |

**Committed files:** only `*.example.yaml` with `os.environ/...` references and placeholders.

---

## Optional: Ollama

1. Install and run [Ollama](https://ollama.com/) locally (`127.0.0.1:11434` default).
2. Uncomment / adapt the **Ollama** block in `litellm_config.example.yaml` (adjust `model` and `api_base` per LiteLLM + Ollama model names).
3. Set app settings so `defaultHintModel` / `defaultClassifierModel` (and optionally deep) match those **`model_name`** values.
4. Health: `pnpm exec` or `pwsh -File scripts/litellm-health.ps1`; chat probe: `pwsh -File scripts/litellm-chat.ps1 -Model <alias>`.

No Ollama install is required to **clone or build** the repo.

---

## Optional: OpenRouter

1. Obtain an OpenRouter API key; export `OPENROUTER_API_KEY` in the shell that starts LiteLLM.
2. Add `model_list` entries with `openrouter/...` upstream ids (see example yaml comments).
3. Point app model fields at your chosen **`model_name`** aliases.

Use OpenRouter when you want one key and many upstreams; still keep alias strings stable in team docs.

---

## Optional: local small models for cheap tasks

- Map **classifier** and **fast hint** to the same small local alias for minimum cloud spend during dev.
- **Deep think** can remain on cloud for quality.
- Re-run [`promptfoo`](promptfoo.md) and manual hint smoke after changing models — behavior is not guaranteed equivalent.

---

## Repo scripts (connectivity only)

| Script | Proves |
|--------|--------|
| [`scripts/litellm-health.ps1`](../scripts/litellm-health.ps1) | Proxy liveliness endpoint |
| [`scripts/litellm-chat.ps1`](../scripts/litellm-chat.ps1) | One `/v1/chat/completions` round-trip for a given **alias** |

They do **not** install LiteLLM or Ollama.

---

## Measured claims

Latency, cost, and quality comparisons between providers are **targets** until recorded per [`benchmarks.md`](benchmarks.md).

---

## Related

- Agent-facing model **class** vs task type: [`model-task-scorecard.md`](model-task-scorecard.md) (Cursor/agents, not LiteLLM yaml).
- Langfuse metadata uses app model ids as reported: [`langfuse.md`](langfuse.md).
