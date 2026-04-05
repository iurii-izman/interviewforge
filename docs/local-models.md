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

## LiteLLM proxy runbook (operator)

### 1. Copy config (machine-local)

1. Copy [`config/litellm/litellm_config.example.yaml`](../config/litellm/litellm_config.example.yaml) to a path **outside git** (or a gitignored file).
2. Edit `model_list` so each `model_name` matches the **alias strings** the app will send (defaults in [`llm-routing.md`](llm-routing.md)), unless you intentionally change app settings to new aliases.
3. Ensure `litellm_params.model` and `api_key` / `api_base` match your chosen upstream (Anthropic env, Ollama, OpenRouter, etc.).

### 2. Export secrets in the proxy shell

Upstream keys (e.g. `ANTHROPIC_API_KEY`, `OPENROUTER_API_KEY`) belong in the **environment of the process that starts LiteLLM**, not in InterviewForge `settings.json`.

### 3. Start LiteLLM

Use the install path you prefer ([LiteLLM proxy docs](https://docs.litellm.ai/docs/proxy/deploy)). Listen on the host/port you will put in the app (default expectation: `http://127.0.0.1:4000`).  
Details and patterns: [`config/litellm/README.md`](../config/litellm/README.md).

### 4. Health-check the gateway

```powershell
pnpm litellm:health
```

Uses `GET {base}/health/liveliness`. Optional: set `LITELLM_BASE_URL` if the proxy is not on `http://127.0.0.1:4000`.  
**Green** = HTTP listener responds; **not** proof that aliases or upstream keys work.

On Windows, if `litellm` fails during startup with a console `UnicodeEncodeError`, start it via:

```powershell
pnpm litellm:proxy:start
```

This helper forces UTF-8 console settings (`PYTHONIOENCODING=utf-8`, `PYTHONUTF8=1`) before launching the proxy.

### 5. Optional chat probe

```powershell
pwsh -File scripts/litellm-chat.ps1 -Model claude-haiku-4-5-20251001
```

(Adjust `-Model` to your alias.) Requires proxy up, correct keying, and a valid `model_list` entry.

### 6. Point the app at the proxy

1. **Настройки** → LiteLLM base URL = same origin as step 3.  
2. Model fields empty → repo defaults apply; or set explicit aliases that exist in **your** `model_list`.  
3. If the proxy uses `master_key`, store the bearer in Credential Manager (see [`runtime-bringup.md`](runtime-bringup.md)).

### 7. Aggregated operator snapshot (report-only)

```powershell
pnpm operator:readiness
```

Emits JSON: MCP repo precheck, optional `mcp.local.json` placeholder warnings, LiteLLM liveliness, plus a **`human_only_actions`** list. **Exit code is always 0** — interpret via `overall_status` in the JSON.

---

## Human-only vs repo-prepared (boundary)

| Repo / automation can provide | Human / live environment must provide |
|------------------------------|----------------------------------------|
| Example yaml, docs, `pnpm litellm:health`, `pnpm operator:readiness`, `litellm-chat.ps1` | Install and run LiteLLM (or Docker), choose port |
| | Upstream accounts, billing, API keys in proxy env |
| | Firewall / VPN / corporate proxy decisions |
| | App settings + Credential Manager on the developer PC |
| | Proof that a **specific** model alias works end-to-end (manual hint in app) |

**Cursor / AI** should stop at generating configs and scripts; it must **not** pretend upstream keys, billing, or network policy are satisfied.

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

| Command / script | Proves |
|------------------|--------|
| `pnpm litellm:health` → [`scripts/litellm-health.ps1`](../scripts/litellm-health.ps1) | Proxy **`/health/liveliness`** (optional `LITELLM_BASE_URL`) |
| [`scripts/litellm-chat.ps1`](../scripts/litellm-chat.ps1) | One `/v1/chat/completions` round-trip for a given **alias** |
| `pnpm mcp:local-sanity` | `mcp.local.json` parses; warns on `REPLACE_*` / `YOUR_GITHUB_PAT` placeholders |
| `pnpm operator:readiness` | JSON roll-up: MCP precheck + local sanity + LiteLLM liveliness + human-only reminders |

They do **not** install LiteLLM, Ollama, or Cursor.

---

## Measured claims

Latency, cost, and quality comparisons between providers are **targets** until recorded per [`benchmarks.md`](benchmarks.md).

---

## Related

- Agent-facing model **class** vs task type: [`model-task-scorecard.md`](model-task-scorecard.md) (Cursor/agents, not LiteLLM yaml).
- Langfuse metadata uses app model ids as reported: [`langfuse.md`](langfuse.md).
