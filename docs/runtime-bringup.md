# Runtime Bring-up

This runbook closes the gap between "the code exists" and "the real local runtime path has been proven".

It is **verification lane 3** (runtime proof): local, manual, and key-dependent. It is **not** what `pnpm test:acceptance` / `pnpm test:automation` or `pnpm verify` exercise; those use mock-backed Tauri in the browser. See [`verification-lanes.md`](verification-lanes.md).

Use this when you need to validate:

- local LiteLLM proxy reachability
- app settings and credential storage
- real `pnpm tauri dev` runtime
- one end-to-end hint through the real Rust backend

This is intentionally narrower than a full release checklist.

## What Codex Can Do vs. What Still Needs a Developer

Codex can prepare the non-secret scaffolding:

- LiteLLM config template: `config/litellm/litellm_config.example.yaml` (see [`config/litellm/README.md`](../config/litellm/README.md))
- Local-first / optional upstreams: [`docs/local-models.md`](local-models.md)
- app settings example: `config/app/settings.example.json`
- proxy health check: `scripts/litellm-health.ps1`
- proxy request check: `scripts/litellm-chat.ps1`
- local environment report: `scripts/runtime-preflight.ps1`
- B02 runtime proof report: `scripts/runtime-b02-report.ps1`

Developer action is still required for:

- real provider keys
- optional proxy auth key choice
- clicking through the Tauri UI
- validating one real hint session and, optionally, Deepgram

## Paths and Contracts

- App settings path: `%AppData%\com.interviewforge.app\settings.json`
- SQLite path: `%LocalAppData%\com.interviewforge.app\interviewforge.db`
- Windows Credential Manager service: `com.interviewforge.app.credentials`
- LiteLLM endpoint expected by the app: `POST /v1/chat/completions`

Code references:

- settings schema: `src-tauri/src/settings.rs`
- credential slots: `src-tauri/src/credentials.rs`
- LiteLLM client path: `src-tauri/src/litellm.rs`
- **Routing policy (models, purposes):** [`docs/llm-routing.md`](llm-routing.md)
- knowledge flow: `src/KnowledgeShell.tsx`
- live flow: `src/LiveShell.tsx`

## Step 1. Run the Local Preflight Report

From the repo root:

```powershell
pwsh -File scripts/runtime-preflight.ps1
```

Expected:

- `python`, `pnpm`, and `cargo` are present
- `database_exists` may already be `true`
- `settings_exists` can still be `false`
- `proxy.status` will stay `unreachable` until LiteLLM is running

## Step 2. Prepare LiteLLM Config

Copy the example:

```powershell
New-Item -ItemType Directory -Force C:\Dev\litellm-local | Out-Null
Copy-Item config\litellm\litellm_config.example.yaml C:\Dev\litellm-local\litellm_config.yaml
notepad C:\Dev\litellm-local\litellm_config.yaml
```

Keep the `model_name` values aligned with the app:

- `claude-haiku-4-5-20251001`
- `claude-sonnet-4-6-20250514`

If your upstream provider uses different deployment identifiers, change only `litellm_params.model`.
Example: keep the app alias `claude-sonnet-4-6-20250514`, but route it to upstream `anthropic/claude-sonnet-4-6`.

## Step 3. Provide the Real Upstream Secret

Set one real provider key in the shell that will run LiteLLM. Example for Anthropic:

```powershell
$env:ANTHROPIC_API_KEY = 'PASTE_REAL_KEY_HERE'
```

Do not put upstream provider secrets into the app UI.

If you choose to enable LiteLLM proxy auth with `master_key`, the app field `LiteLLM API key (если нужен)` should receive only that proxy key.

## Step 4. Start LiteLLM

Use the official LiteLLM proxy flow from [LiteLLM docs](https://docs.litellm.ai/).

Typical CLI path:

```powershell
python -m pip install "litellm[proxy]"
litellm --config C:\Dev\litellm-local\litellm_config.yaml
```

The only requirement for InterviewForge is that a local OpenAI-compatible proxy is listening on `http://127.0.0.1:4000`.

## Step 5. Validate the Proxy Before Opening the App

Health:

```powershell
pwsh -File scripts/litellm-health.ps1
```

Chat completion:

```powershell
pwsh -File scripts/litellm-chat.ps1 -Model claude-haiku-4-5-20251001
```

If you enabled proxy auth:

```powershell
pwsh -File scripts/litellm-chat.ps1 -Model claude-haiku-4-5-20251001 -ApiKey sk-local-proxy-key
```

Do not continue until both checks are green.

## Step 6. Run the Real Tauri Runtime

From the repo root:

```powershell
pnpm tauri dev
```

Do not use plain `pnpm dev` for this validation. The IPC and native backend path are only real under Tauri.

## Step 7. Save App Settings

Open the `Настройки` screen and fill these fields:

- `LiteLLM base URL`: `http://127.0.0.1:4000`
- `Модель подсказок (по умолчанию)`: `claude-haiku-4-5-20251001`
- `Модель классификатора (по умолчанию)`: `claude-haiku-4-5-20251001`
- `Модель Deep Think (по умолчанию)`: `claude-sonnet-4-6-20250514`
- `Основной язык`: `ru` or `en`

Credentials:

- `LiteLLM API key (если нужен)`: only if the proxy requires auth
- `Deepgram API key`: optional for the first runtime proof

Then press `Сохранить`.

Expected:

- `%AppData%\com.interviewforge.app\settings.json` is created
- saved key badges appear in the UI for stored credentials

## Step 8. Create a Profile and Draft Session

Open `База знаний`:

1. Press `Новый профиль`
2. Fill at least `Имя`, `Целевая роль`, and `Язык профиля`
3. Press `Сохранить профиль`
4. In `Черновик сессии`, choose a built-in domain
5. Press `Создать черновик (draft)`

Expected:

- one session appears with status `draft`

## Step 9. Prove the Real Hint Path with Mock STT

Open `Live`:

1. Select the profile
2. Select the draft session
3. Press `Запустить mock STT`
4. Wait for a detected question
5. If auto-hint does not fire, press `Подсказка (fast)`
6. After the first hint completes, press `Deep Think`

Expected:

- transcript appears
- hint panel fills with `[ANSWER]` and `[ADVICE]`
- provider/model badge updates
- cost line updates

This is the fastest real proof because it exercises the Rust backend, SQLite, and LiteLLM without requiring live microphone audio.

## Step 10. Optional Deepgram Validation

Only after the mock path is proven:

1. Save `Deepgram API key` in `Настройки`
2. Return to `Live`
3. Optionally enable `Системный звук (WASAPI loopback), только Windows`
4. Press `Запустить Deepgram STT`
5. Press `Остановить Deepgram`

Expected:

- status changes away from idle
- stopping returns the session to an idle listening-ready state

## Deepgram runtime diagnostics (DG-03)

Repeatable troubleshooting without extra telemetry: the native backend appends lines to a **local file** (no API keys in messages). On **Live**, the optional in-app checkbox **«Режим диагностики Live»** repeats this path as a reminder (see [`runtime-observability.md`](runtime-observability.md) § In-app inspect / debug); log content is still read via the commands below or Explorer.

| Item | Location |
|------|----------|
| Log file | `%LOCALAPPDATA%\com.interviewforge.app\logs\deepgram-runtime.log` |
| Line prefix | `[deepgram]` (grep-friendly) |

**Collect evidence in one command** (writes `evidence/deepgram-runtime-<utc>.log.txt` under the repo root; folder is gitignored):

```powershell
pnpm deepgram:evidence
```

Equivalent:

```powershell
pwsh -File scripts/deepgram-runtime-evidence.ps1
```

**Quick tail** (optional second command while reproducing):

```powershell
pnpm deepgram:log -- -Lines 120
```

Follow mode (PowerShell `Get-Content -Wait`):

```powershell
pwsh -File scripts/deepgram-log-tail.ps1 -Follow -Lines 50
```

What to attach with the excerpt: Live **status** phase/detail, whether **WASAPI loopback** was on, and **session id** (short id is enough). Log lines include `session_id=…`, `connect_attempt`, and `websocket_handshake_*` for handshake issues.

## Definition of Done

The external runtime blocker is closed when all of the following are true:

1. LiteLLM health check returns success
2. LiteLLM chat completion returns success
3. `settings.json` exists under `%AppData%`
4. one real `mock STT -> fast hint -> Deep Think` flow completes under `pnpm tauri dev`
5. if Deepgram is in scope, one start/stop cycle also succeeds

You can also run the repo-local proof report:

```powershell
pwsh -File scripts/runtime-b02-report.ps1
```

Expected:

- `b02_minimum_done = true`

## After B02: benchmark evidence (optional)

To capture a **timestamped Markdown row** for `docs/benchmarks.md` (proof-level facts, not fake latency):

```powershell
pwsh -File scripts/benchmark-evidence-scaffold.ps1
```

Or from the repo root: `pnpm benchmark:evidence`.

Paste only rows that match what you actually observed; use label **measured** for the B02 proof row only when `b02_minimum_done` is `true`. Details: [`benchmarks.md`](benchmarks.md).

## What to Report Back

Capture only facts:

- LiteLLM health result
- LiteLLM completion test result
- whether `settings.json` was created
- whether credential badges appeared
- which domain was used for the draft session
- whether `mock STT -> fast hint -> Deep Think` succeeded
- whether Deepgram was tested
- if Deepgram failed: output of `pnpm deepgram:evidence` (or path to the generated `evidence/*.log.txt`)
- the first precise failure point if anything broke
