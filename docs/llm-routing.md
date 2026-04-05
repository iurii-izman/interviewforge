# LLM routing (LiteLLM)

This document is the **app-side** routing policy: one OpenAI-compatible gateway (LiteLLM proxy), model ids as **alias strings** sent by the app, and three separate **call purposes** in the Rust backend. Each alias is resolved to an upstream by **your** LiteLLM `model_list` (not by this doc).

**Operator / local-first examples** (Ollama, OpenRouter, secrets, fallbacks): [`local-models.md`](local-models.md).  
**Example proxy yaml:** [`config/litellm/litellm_config.example.yaml`](../config/litellm/litellm_config.example.yaml).  
**Operator readiness report (repo + optional proxy ping):** `pnpm operator:readiness`.

## Request flow: app vs operator gateway

```text
[InterviewForge Tauri]
        │  POST {litellmBaseUrl}/v1/chat/completions
        │  body.model = alias string (hint / classifier / deep think)
        ▼
[LiteLLM proxy — operator process]
        │  model_list maps alias → upstream (Anthropic, Ollama, OpenRouter, …)
        │  upstream API keys live in proxy env — not in app UI
        ▼
[Upstream provider API]
```

**App responsibilities:** URL, optional proxy bearer, three alias strings, retries/timeouts/circuit breaker against the **gateway** (`litellm.rs`).  
**Operator responsibilities:** Running LiteLLM, `model_list`, upstream keys, optional `master_key`, network exposure.

## Transport and endpoint

- The app sends `POST {litellm_base_url}/v1/chat/completions` with JSON body (`model`, `messages`, `max_tokens`, `temperature`, `stream: false`).
- Implementation: `src-tauri/src/litellm.rs` (`post_chat_completion`).
- `litellm_base_url` comes from **Settings** (`settings.json`); default in code is `http://127.0.0.1:4000` (`src-tauri/src/settings.rs`).

## Credential (optional)

- If the proxy requires a bearer token, the app sends `Authorization: Bearer …` using the secret stored in Windows Credential Manager (`CredentialSlot::LitellmApiKey`).
- Upstream provider API keys (e.g. Anthropic) belong in the **LiteLLM process environment**, not in the app UI. See [`runtime-bringup.md`](runtime-bringup.md).

## Default model aliases (repo defaults)

When a settings field is **empty**, the backend substitutes:

| Setting field (`settings.json`) | Rust constant | Default alias string |
|---------------------------------|---------------|----------------------|
| `defaultHintModel` | `DEFAULT_HINT_MODEL` | `claude-haiku-4-5-20251001` |
| `defaultClassifierModel` | `DEFAULT_CLASSIFIER_MODEL` | `claude-haiku-4-5-20251001` |
| `defaultDeepThinkModel` | `DEFAULT_DEEP_THINK_MODEL` | `claude-sonnet-4-6-20250514` |

Source: `src-tauri/src/litellm.rs` (`LlmRoutingSnapshot::from_settings`).

Operators may override any of these strings in **Настройки**; the app does not validate that the id exists on the proxy — LiteLLM returns an error if the alias is unknown.

## Call purposes (what uses which model)

| Purpose | Code path | Model field used | Prompt / notes |
|---------|-----------|------------------|----------------|
| **Stage C classifier** | `LitellmStageC::classify` → `post_chat_completion` | `classifier_model` | System: `classifier.md`; bounded user content from context builder; `max_tokens` 32, `temperature` 0.0 |
| **Fast hint** | `llm_run_hint` with `deepThink: false` | `hint_model` | System: domain file + `hint.md`; user: assembled hint context; `max_tokens` 1024, `temperature` 0.35 |
| **Deep Think** | `llm_run_hint` with `deepThink: true` | `deep_think_model` | Same prompt assembly as fast hint; `max_tokens` 2048, `temperature` 0.45 |

Source: `src-tauri/src/litellm.rs`, `src-tauri/src/llm_commands.rs`.

**Cost / SQLite labels:** fast → `llm_hint`; deep → `llm_deep_think`; classifier → `llm_classifier` (via detector pipeline).

## LiteLLM example mapping (operator)

The repo ships [`config/litellm/litellm_config.example.yaml`](../config/litellm/litellm_config.example.yaml). Keep **`model_name`** values equal to the app alias strings you use in settings (defaults in the table above), unless you intentionally override settings to new aliases (e.g. local `if-local-*` names from [`local-models.md`](local-models.md)).

**Default example split:**

- `claude-haiku-4-5-20251001` → fast hint + classifier (Haiku-class upstream; classifier uses low temperature in app).
- `claude-sonnet-4-6-20250514` → Deep Think only (Sonnet-class upstream).

Change only **`litellm_params.model`** (and `api_key` source) when the upstream id differs; keep **`model_name`** stable for the app unless you change app settings to match.

## Operator-controlled vs app-controlled

| Piece | Who sets it |
|-------|-------------|
| Proxy listening URL | App settings `litellmBaseUrl` |
| Which string is sent as `model` | App settings (or empty → defaults above) |
| Proxy auth secret | App Credential Manager slot (optional) |
| Upstream routing, keys, `model_list` | Operator: LiteLLM config + environment |
| Retries, timeouts, circuit breaker | App (`litellm.rs`, `llm_reliability`) — not user-configurable in UI |

## Related docs

- Local-first proxy / Ollama / OpenRouter: [`local-models.md`](local-models.md)
- Bring-up and B02 proof: [`runtime-bringup.md`](runtime-bringup.md)
- Benchmarks and **measured** discipline: [`benchmarks.md`](benchmarks.md)
- Prompt assembly: [`prompt-pack.md`](prompt-pack.md), [`context-builder.md`](context-builder.md)
