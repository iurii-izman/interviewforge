# LLM routing (LiteLLM)

This document is the **explicit routing policy** for the current stack: one OpenAI-compatible gateway (LiteLLM proxy), model ids as **aliases** resolved by the proxy config, and three separate **call purposes** in the Rust backend.

It is **not** a provider roadmap: no Ollama, no extra vendors beyond what you configure in LiteLLM.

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

## Local LiteLLM example mapping

The repo ships `config/litellm/litellm_config.example.yaml`. Keep **`model_name`** values equal to the app alias strings above; change **`litellm_params.model`** if your provider uses different upstream ids.

**Intended split for the example file:**

- `claude-haiku-4-5-20251001` → fast hint + classifier (Haiku-class, low temperature in app for classifier).
- `claude-sonnet-4-6-20250514` → Deep Think only (Sonnet-class).

## Operator-controlled vs app-controlled

| Piece | Who sets it |
|-------|-------------|
| Proxy listening URL | App settings `litellmBaseUrl` |
| Which string is sent as `model` | App settings (or empty → defaults above) |
| Proxy auth secret | App Credential Manager slot (optional) |
| Upstream routing, keys, `model_list` | Operator: LiteLLM config + environment |
| Retries, timeouts, circuit breaker | App (`litellm.rs`, `llm_reliability`) — not user-configurable in UI |

## Related docs

- Bring-up and B02 proof: [`runtime-bringup.md`](runtime-bringup.md)
- Benchmarks and **measured** discipline: [`benchmarks.md`](benchmarks.md)
- Prompt assembly: [`prompt-pack.md`](prompt-pack.md), [`context-builder.md`](context-builder.md)
