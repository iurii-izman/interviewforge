# LiteLLM operator config (examples)

Files here are **templates** for the **LiteLLM proxy process** — not read by the InterviewForge app at runtime.

| File | Purpose |
|------|---------|
| [`litellm_config.example.yaml`](litellm_config.example.yaml) | Anthropic defaults aligned with app alias strings; optional commented blocks for Ollama / OpenRouter. |

**App-side truth** (which `model` strings the app sends, three purposes): [`docs/llm-routing.md`](../../docs/llm-routing.md).  
**Local-first operator runbooks** (install optional, secrets, fallbacks): [`docs/local-models.md`](../../docs/local-models.md).

Copy the example to a path **outside** the repo or to a gitignored local file, set upstream env vars, then start the proxy per LiteLLM docs.
