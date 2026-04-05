# Cursor Autopilot Rollout

Дата: 2026-04-05

## Назначение

Этот документ разбивает усиление `InterviewForge` на **крупные блоки**, которые можно выполнять в несколько заходов через Cursor с максимально возможным автопилотом.

Цель не в том, чтобы Cursor “думал обо всём сразу”, а в том, чтобы он:

1. брал **один крупный блок**;
2. работал **в чётких границах**;
3. доводил блок **до конца**;
4. запускал нужные проверки;
5. останавливался на границе блока;
6. оставлял понятный результат для следующего захода.

---

## Как использовать

### Базовый режим

Для каждого захода в Cursor:

1. Открой этот файл.
2. Выбери **ровно один** блок.
3. Передай Cursor prompt из секции `Prompt For Cursor`.
4. Не смешивай блоки в одной сессии, если это не указано явно.

### Статус блоков

| Блок | Название | Статус |
|---|---|---|
| 1 | Repo Control Plane Hardening | Done |
| 2 | Verification and Eval Hardening | Done |
| 3 | Observability and Metrics | Done |
| 4 | Operator Layer and Local MCP Enablement | Done |

Когда Cursor завершает блок, он должен обновить статус на `Done` и коротко зафиксировать результат в секции `Block Outcome Notes`.

---

## Общие правила для всех блоков

- Делать **только один блок за проход**.
- Не менять архитектуру вне scope блока.
- Не добавлять новые крупные зависимости без явной необходимости внутри блока.
- Не коммитить секреты, токены, реальные DSN, PAT, master keys.
- Не трогать `main`-workflow шире, чем требуется для блока.
- В конце блока запускать только те команды, которые указаны в `Verification`.
- Если блок требует внешней авторизации, сервиса или локального инструмента, которых нет в репозитории, Cursor должен:
  - подготовить код, конфиги, docs и скрипты;
  - явно остановиться на human-only шаге;
  - не пытаться “симулировать” недоступную внешнюю систему.

---

## Block 1 — Repo Control Plane Hardening

### Цель

Сделать базовый control plane проекта более жёстким и исполнимым:

- зафиксировать risk register по dependency warnings;
- стандартизировать local-only MCP слой;
- подготовить стабильный вход для следующих блоков;
- уменьшить вероятность того, что Cursor будет игнорировать процессные границы.

### Почему это первый блок

Он почти не требует внешней инфраструктуры, но создаёт основу для всех следующих проходов.

### Scope

- `docs/`
- `.cursor/rules/`
- `.cursor/mcp.local.example.json`
- `.cursor/mcp.local.extended.example.json`
- `scripts/`
- при необходимости `README.md` и `AGENTS.md`

### Out of Scope

- реальные production credentials;
- реальные Sentry/Langfuse/LiteLLM аккаунты;
- глубокая переработка Rust runtime;
- CI изменения, не относящиеся к control plane.

### Что нужно реализовать

1. Добавить **dependency risk register**:
   - список текущих предупреждений из `pnpm rust:deps`;
   - разделение на direct vs transitive;
   - статус: accept / monitor / act-later;
   - owner и trigger для пересмотра.

2. Довести local MCP слой до готового рабочего набора:
   - единый понятный документ “как включить local-only MCP”;
   - рабочие server IDs;
   - согласованные примеры для `filesystem`, `memory`, `sqlite-dev`, `obsidian`, `sentry`.

3. Усилить autopilot discipline:
   - отдельное правило для Cursor на исполнение блоков;
   - короткий протокол “один блок за одну сессию”.

4. При необходимости:
   - улучшить `pnpm mcp:precheck`;
   - добавить report-only скрипт для проверки локальной MCP-конфигурации без секретов.

### Deliverables

- risk register в `docs/`;
- обновлённые инструкции по local-only MCP;
- Cursor rule для block-based execution;
- если нужно, precheck/report script.

### Verification

- `pnpm smoke`
- `pnpm mcp:precheck`

### Definition of Done

- существует явный risk register;
- local-only MCP documented как практический runbook, а не как разрозненные заметки;
- Cursor rule для block-execution добавлена;
- smoke не сломан.

### Prompt For Cursor

```text
Read @docs/cursor-autopilot-rollout.md and execute Block 1 only.

Rules:
- Stay strictly within Block 1 scope.
- Prefer repo-native changes: docs, rules, scripts, examples.
- Do not touch runtime architecture unless Block 1 explicitly requires it.
- Do not add secrets or fake credentials.
- If external auth is needed, prepare the code/docs and stop at the human-only boundary.

Required outcomes:
- add a dependency risk register based on the current rust:deps output;
- standardize local-only MCP docs/examples/server IDs;
- add or refine Cursor execution rules so future blocks can run more safely on autopilot;
- run the required verification commands;
- update the Block 1 status in @docs/cursor-autopilot-rollout.md to Done and add a short completion note.
```

---

## Block 2 — Verification and Eval Hardening

### Цель

Поднять verification discipline с “есть хорошие инструменты” до “есть реально жёсткий quality gate”.

### Scope

- `promptfooconfig*.yaml`
- `docs/promptfoo*.md`
- `docs/verification-lanes.md`
- `docs/release-readiness.md`
- `scripts/`
- `.github/workflows/ci.yml`
- при необходимости `package.json`, `justfile`, `AGENTS.md`

### Out of Scope

- реальный provider-backed eval с живыми ключами;
- большие изменения prompt runtime в приложении;
- observability implementation вне report/check scripts.

### Что нужно реализовать

1. Уточнить модель gate-ов:
   - что идёт в PR gate;
   - что идёт в nightly/manual gate;
   - что идёт в RC gate.

2. Усилить deterministic eval layer:
   - domain coverage;
   - redteam discipline;
   - static prompt layer checks;
   - fail-fast там, где это оправдано.

3. Сделать CI и локальные команды более прозрачными:
   - чтобы было понятно, какой lane что гарантирует;
   - чтобы изменения prompt layer не проходили без достаточной проверки.

4. По возможности:
   - добавить отдельный workflow/job для extended deterministic eval;
   - не тащить provider-backed платные проверки в default CI.

### Deliverables

- обновлённые Promptfoo suites и docs;
- усиленный CI / nightly / manual routing;
- более строгий release-readiness flow;
- ясная карта “что именно обязателен запускать при изменении prompt layer”.

### Verification

- `pnpm promptfoo:eval`
- `pnpm promptfoo:eval:full`
- `pnpm test:automation`

### Definition of Done

- deterministic full/redteam flows описаны и реально исполняются;
- CI и docs совпадают;
- prompt-layer changes имеют понятный mandatory path;
- automation lane не сломана.

### Prompt For Cursor

```text
Read @docs/cursor-autopilot-rollout.md and execute Block 2 only.

Rules:
- Stay within Block 2 files and responsibilities.
- Strengthen verification without requiring live paid providers in default CI.
- Keep the default CI deterministic and provider-free where possible.
- Align scripts, docs, and workflows so they tell the same story.

Required outcomes:
- harden Promptfoo and related verification flows;
- make the CI / nightly / RC split explicit;
- update docs so the quality gates are unambiguous;
- run the required verification commands;
- update the Block 2 status in @docs/cursor-autopilot-rollout.md to Done and add a short completion note.
```

---

## Block 3 — Observability and Metrics

### Цель

Довести observability из состояния “полезные интеграции есть” до состояния “их можно использовать как реальный engineering feedback loop”.

### Scope

- `src-tauri/src/observability.rs`
- `src-tauri/src/litellm.rs`
- `src-tauri/src/llm_commands.rs`
- `src/sentry.ts`
- `scripts/observability-report.ps1`
- `scripts/check-observability.ps1`
- `scripts/weekly-metrics-snapshot.ps1`
- `docs/langfuse.md`
- `docs/runtime-observability.md`
- `docs/engineering-metrics.md`
- `docs/weekly-benchmark-loop.md`

### Out of Scope

- реальные облачные ключи и реальные dashboard actions;
- vendor migration, требующий внешнего аккаунта уже сейчас;
- полная смена Sentry strategy без достаточной необходимости.

### Что нужно реализовать

1. Усилить текущую observability taxonomy:
   - path type;
   - provider/model;
   - session linkage;
   - failure kind;
   - cost / usage;
   - более стабильные metadata поля.

2. Сделать report/check scripts полезнее:
   - явный отчёт по конфигурации observability;
   - понятный статус “configured / partially configured / missing”;
   - weekly metrics snapshot как реальный operational artifact.

3. Подготовить переход к более стандартному tracing path:
   - не обязательно полностью мигрировать на OTel в этом блоке;
   - но нужно сделать docs и код так, чтобы следующий шаг был ясен.

4. Снизить диагностическую слепоту:
   - лучшее связывание LiteLLM failure tags с Sentry;
   - более явная документация по frontend/backend coverage.

### Deliverables

- улучшенная observability taxonomy;
- более полезные observability scripts;
- усиленная weekly metrics discipline;
- обновлённые docs по Langfuse/Sentry/metrics.

### Verification

- `pnpm smoke`
- `pnpm observability:check`
- `pnpm observability:report`
- `pnpm metrics:weekly`

### Definition of Done

- observability reports дают практический, а не номинальный сигнал;
- Langfuse/Sentry integration описана и размечена лучше;
- weekly metrics snapshot можно реально использовать как repeatable artifact;
- smoke не сломан.

### Prompt For Cursor

```text
Read @docs/cursor-autopilot-rollout.md and execute Block 3 only.

Rules:
- Stay within Block 3 scope.
- Improve observability quality without requiring live external credentials in-repo.
- Favor additive and structured changes over rewriting the whole stack.
- Prepare the system for more standard tracing later, but do not invent fake runtime integrations.

Required outcomes:
- strengthen observability taxonomy and reports;
- improve weekly metrics output and documentation;
- align Langfuse/Sentry docs with the actual code paths;
- run the required verification commands;
- update the Block 3 status in @docs/cursor-autopilot-rollout.md to Done and add a short completion note.
```

---

## Block 4 — Operator Layer and Local MCP Enablement

### Цель

Подготовить всё, что AI может сделать для operator-side слоя:

- LiteLLM proxy runbook;
- local-first model routing recipes;
- local MCP activation path;
- health checks и безопасные примеры.

Этот блок намеренно идёт последним, потому что здесь больше всего human-only шагов.

### Scope

- `config/litellm/`
- `docs/local-models.md`
- `docs/llm-routing.md`
- `docs/mcp-setup.md`
- `docs/mcp-local-recipes.md`
- `scripts/`
- при необходимости `README.md`, `AGENTS.md`

### Out of Scope

- запуск реального платного proxy c рабочими ключами;
- коммит реальных локальных путей пользователя;
- реальная авторизация в Sentry/Langfuse/OpenRouter/Anthropic/OpenAI;
- коммит machine-specific config.

### Что нужно реализовать

1. Подготовить production-like operator docs:
   - как поднять LiteLLM proxy;
   - как проверить health;
   - как подключить app к proxy;
   - как отличать app-side routing от operator-side gateway.

2. Подготовить machine-safe local examples:
   - `mcp.local.example.json`;
   - local-only recipes;
   - примеры allowlisted roots;
   - stop conditions, где нужен человек.

3. Добавить support scripts, если они реально полезны:
   - proxy health check;
   - local config sanity check;
   - report-only operator readiness script.

4. Чётко отделить:
   - что AI может подготовить сам;
   - что требует ручной авторизации, токенов, локальной установки, выбора путей и реального запуска сервисов.

### Deliverables

- доработанные operator docs;
- улучшенные local config examples;
- полезные support scripts;
- явная секция human-only actions.

### Verification

- `pnpm smoke`
- `pnpm mcp:precheck`
- любые новые report-only scripts из блока

### Definition of Done

- разработчику понятно, как вручную включить operator layer;
- AI подготовил всё, что можно сделать без реальных секретов и локальной авторизации;
- границы human-only части явно зафиксированы.

### Prompt For Cursor

```text
Read @docs/cursor-autopilot-rollout.md and execute Block 4 only.

Rules:
- Stay within Block 4 scope.
- Prepare operator-side infrastructure, but do not pretend to complete steps that require real credentials, local installs, or human authorization.
- Prefer examples, scripts, health checks, and clear runbooks.
- Keep machine-specific values out of git.

Required outcomes:
- harden LiteLLM and local MCP operator docs/examples/scripts;
- make the human-only boundary explicit;
- run the required verification commands;
- update the Block 4 status in @docs/cursor-autopilot-rollout.md to Done and add a short completion note.
```

---

## Block Outcome Notes

### Block 1

- **Done (2026-04-05):** Added [`rust-dependency-risk-register.md`](rust-dependency-risk-register.md) from current `pnpm rust:deps`. Standardized local-only MCP: canonical extended server ids (`filesystem`, `memory`, `sqlite-dev`, `obsidian`, `sentry-workstation`), activation runbook + template [`.cursor/mcp.local.extended.example.json`](../.cursor/mcp.local.extended.example.json), updated [`mcp-setup.md`](mcp-setup.md) / [`mcp-local-recipes.md`](mcp-local-recipes.md) / [`ai-rules-base.md`](ai-rules-base.md) §9. Strengthened [`.cursor/rules/rollout-execution.mdc`](../.cursor/rules/rollout-execution.mdc) + [`general.mdc`](../.cursor/rules/general.mdc). New `pnpm mcp:local-report`; `mcp:precheck` validates extended template JSON and reports canonical extended ids in `mcp.local.json`. Verification: `pnpm smoke`, `pnpm mcp:precheck`.

### Block 2

- **Done (2026-04-05):** Documented **PR vs extended vs RC** gates in [`promptfoo-suites.md`](promptfoo-suites.md), aligned [`verification-lanes.md`](verification-lanes.md), [`release-readiness.md`](release-readiness.md), [`smoke-checks.md`](smoke-checks.md), [`AGENTS.md`](../AGENTS.md). **PR CI** + **`pnpm verify`:** added `pnpm prompt:check`. New [`prompt-eval-extended.yml`](../.github/workflows/prompt-eval-extended.yml) (daily + `workflow_dispatch`): `prompt:check` + `promptfoo:eval:full`. Hardening: [`check-prompt-domain-coverage.ps1`](../scripts/check-prompt-domain-coverage.ps1), dynamic domain eval list, compact + classifier + red-team asserts (R7–R8, strict classifier tests). **`pnpm promptfoo:domain:coverage`**. Verification: `pnpm promptfoo:eval`, `pnpm promptfoo:eval:full`, `pnpm test:automation`.

### Block 3

- **Done (2026-04-05):** Extended Langfuse payload metadata (`obsSchemaVersion`, `outcome`, `appRelease`, `runtimeLayer`, `correlationId`, usage/cost mirrors). `LlmObservation` + Sentry `on_llm_transport_failure` now tags `llm.failure_code` + `app.session_id`; Rust/browser default `app.layer` / `runtime.layer` tags. `observability-report` / `check-observability` emit **configured / partially_configured / missing** roll-up + `recommended_next_steps`. Weekly snapshot schema **`weekly_metrics.v2`** with roll-up passthrough. Docs: [`runtime-observability.md`](runtime-observability.md) (coverage matrix, OTel future), [`langfuse.md`](langfuse.md), [`sentry.md`](sentry.md), [`engineering-metrics.md`](engineering-metrics.md), [`weekly-benchmark-loop.md`](weekly-benchmark-loop.md). Verification: `pnpm smoke`, `pnpm observability:check`, `pnpm observability:report`, `pnpm metrics:weekly`.

### Block 4

- **Done (2026-04-05):** Operator runbook in [`local-models.md`](local-models.md) + expanded [`config/litellm/README.md`](../config/litellm/README.md). App vs gateway flow in [`llm-routing.md`](llm-routing.md). MCP: AI/human boundary in [`mcp-setup.md`](mcp-setup.md); safe placeholder paths + merged example in [`mcp-local-recipes.md`](mcp-local-recipes.md). Scripts: `pnpm litellm:health` (`LITELLM_BASE_URL` support), `pnpm mcp:local-sanity`, `pnpm operator:readiness` (report JSON + `human_only_actions`). [`AGENTS.md`](../AGENTS.md), [`CLAUDE.md`](../CLAUDE.md), [`justfile`](../justfile) updated. Verification: `pnpm smoke`, `pnpm mcp:precheck`, `pnpm operator:readiness`, `pnpm mcp:local-sanity`.

---

## Финальные manual actions разработчика

Это действия, которые **не должен симулировать AI** и которые должен делать человек.

1. Создать, хранить и ротировать реальные секреты:
   - `SENTRY_DSN`
   - `VITE_SENTRY_DSN`
   - `LANGFUSE_PUBLIC_KEY`
   - `LANGFUSE_SECRET_KEY`
   - `LITELLM` master key / upstream provider keys
   - PAT / OAuth tokens для GitHub, Linear, Sentry MCP и т.д.

2. Выбрать и подтвердить реальные локальные пути:
   - allowlisted roots для `filesystem` MCP;
   - путь к dev SQLite;
   - путь к vault для `obsidian` MCP;
   - путь к local memory store.

3. Установить и авторизовать локальные инструменты и сервисы:
   - Cursor local MCP servers;
   - LiteLLM Proxy;
   - optional Ollama / OpenRouter / другие upstream providers;
   - реальные Sentry/Langfuse проекты и ключи.

4. Выполнить реальные runtime-проверки, которые AI не может честно закрыть из коробки:
   - ручной запуск Tauri desktop app;
   - проверка микрофона / системного аудио / loopback;
   - проверка реальной доставки событий в Sentry и Langfuse;
   - проверка реальной работы LiteLLM proxy с живыми upstreams.

5. Принять архитектурные и бюджетные решения:
   - нужен ли реальный LiteLLM Proxy постоянно или только локально;
   - нужен ли переход на OTel в ближайшем цикле;
   - какие eval lanes обязательны в PR, nightly и release;
   - какие advisory warnings временно принимаются как transitive risk.

6. Выполнить организационные действия:
   - ревью PR/диффов Cursor;
   - merge/release approvals;
   - проверка, что docs и реальная operator practice не разошлись.
