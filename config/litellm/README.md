# LiteLLM operator config (examples)

Files here are **templates** for the **LiteLLM proxy process** — not read by the InterviewForge app at runtime.

| File | Purpose |
|------|---------|
| [`litellm_config.example.yaml`](litellm_config.example.yaml) | Anthropic defaults aligned with app alias strings; optional commented blocks for Ollama / OpenRouter. |

**App-side truth** (which `model` strings the app sends, three purposes): [`docs/llm-routing.md`](../../docs/llm-routing.md).  
**Operator runbook** (install, secrets, health, app connection): [`docs/local-models.md`](../../docs/local-models.md).

Copy the example to a path **outside** the repo or to a **gitignored** local file, set upstream env vars, then start the proxy per [LiteLLM deployment docs](https://docs.litellm.ai/docs/proxy/deploy).

---

## Running the proxy (operator — human executes)

The repo does **not** pin a global LiteLLM version; follow upstream install for your OS.

**Typical patterns** (verify flags in current LiteLLM docs):

1. **Python / pip** — install `litellm` in a venv, then run the proxy with a config file you copied from `litellm_config.example.yaml`, listening on a port (commonly **4000** to match app default `http://127.0.0.1:4000`).
2. **Docker** — run the official image, mount your config, publish port **4000** (or another port; then set app `litellmBaseUrl` to match).

**Before start:** export upstream keys in **that same shell** (e.g. `ANTHROPIC_API_KEY`, or `OPENROUTER_API_KEY` if using OpenRouter blocks). Never commit keys into yaml checked into git.

### Windows note

On Windows shells with legacy codepages, `litellm` can fail during startup with a `UnicodeEncodeError` while printing its banner. Use the repo helper so the process starts with UTF-8 console settings:

```powershell
pnpm litellm:proxy:start
```

This wraps `litellm` with `PYTHONIOENCODING=utf-8` and `PYTHONUTF8=1`.

---

## Health checks (repo scripts)

| Check | Command | Proves |
|-------|---------|--------|
| Liveliness | `pnpm litellm:health` or `pwsh -File scripts/litellm-health.ps1` | HTTP reachability of `{base}/health/liveliness` |
| Optional URL | Set `LITELLM_BASE_URL` (Process/User env) to match app settings | Same script reads env when `-BaseUrl` is omitted |

**Does not prove:** that model aliases resolve, that upstream keys are valid, or app-level latency. Use `scripts/litellm-chat.ps1 -Model <alias>` for a single chat completion probe when the proxy is up.

---

## How the app connects

1. **URL:** App setting `litellmBaseUrl` in `settings.json` (default in code: `http://127.0.0.1:4000`).
2. **Auth:** If the proxy uses `master_key`, the app sends `Authorization: Bearer …` from Windows Credential Manager (`litellm_api_key` slot) — see [`runtime-bringup.md`](../../docs/runtime-bringup.md).
3. **Models:** The app sends three **alias** strings (hint / classifier / deep think). The **proxy** maps each alias to an upstream via `model_list` — see [`docs/llm-routing.md`](../../docs/llm-routing.md) vs **gateway** config here.

**Operator vs app:** The app never reads this folder. Changing only files under `config/litellm/` does nothing until a **running** LiteLLM process loads a copy of that config.

---

## Human-only boundary

| Prepared in repo (AI / git) | Requires a human / live system |
|-----------------------------|--------------------------------|
| Example yaml, docs, health scripts | Installing Python/Docker/LiteLLM |
| | Creating upstream API accounts and keys |
| | Choosing listen port and firewall rules |
| | Copying config to a secure path and starting the process |
| | Setting app settings + Credential Manager on Windows |

Full checklist: [`docs/local-models.md`](../../docs/local-models.md) § *Human-only vs repo-prepared*.
