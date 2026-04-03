# InterviewForge: Preparation Plan for Cursor Autopilot

**Source spec:** `InterviewForge_v1.4_Final.md`  
**Purpose:** подготовить проект к поэтапной реализации MVP через Cursor Autopilot без big-bang prompt.

---

## 1. Objective

Сначала нужно подготовить среду, контракты и исходные артефакты, а уже потом отдавать отдельные, ограниченные задачи автопилоту.  
Для этого план делится на:

- ручные решения, которые должен зафиксировать владелец продукта;
- подготовительные инженерные шаги;
- порядок постановки задач Cursor;
- критерии готовности перед стартом кодинга.

---

## 2. Working Assumptions

Пока план строится на таких предположениях:

- стартуем **с пустого репозитория**;
- целевая платформа для MVP: **Windows 11 only**;
- первый релиз: **desktop-first, local-first**, без cloud sync;
- основной поток MVP: **system audio -> STT -> detector -> hint -> review**;
- Cursor используется как агент для scaffold/frontend/general orchestration;
- сложные backend-задачи на Rust позже можно отдавать Claude Code отдельно.

Если хотя бы одно из предположений неверно, backlog надо скорректировать до старта.

---

## 3. Rule for Autopilot

Cursor нельзя отдавать задачу уровня “собери весь продукт по спецификации”.  
Нужен режим:

1. один milestone за раз;
2. один явный deliverable;
3. проверяемый exit criteria;
4. после каждого шага — ручная проверка и только потом следующий prompt.

Иначе будет деградация качества по архитектуре, безопасности, Tauri capabilities и data model.

---

## 4. Phase 0: Decision Freeze

Это не задачи для Cursor. Это нужно решить вручную до кодинга.

### 0.1 Confirm MVP boundary

Зафиксировать, что в первый цикл точно входит:

- live transcript;
- question detector;
- hint panel;
- profile CRUD;
- story cards;
- domain profiles;
- review export;
- session history;
- hotkeys;
- cost meter.

И что точно **не** входит в первый цикл:

- screenshot/vision;
- STT fallback;
- advanced analytics;
- cloud sync;
- stealth-related UX;
- multi-user.

### 0.2 Choose LiteLLM mode for MVP

Нужно выбрать один вариант:

- `Mode A`: LiteLLM как отдельный локальный процесс рядом с приложением;
- `Mode B`: прямые HTTP-вызовы к провайдерам в MVP, а LiteLLM добавить позже;
- `Mode C`: embedded gateway path, если будет понятная упаковка.

Это критическое решение. Оно влияет на packaging, dev setup, IPC и настройки.

### 0.3 Choose audio scope for MVP

Нужно зафиксировать:

- только `WASAPI loopback`;
- `loopback + microphone`;
- или сначала только transcript simulator/mock stream, а реальный capture вторым этапом.

Без этого нельзя нормально разложить backend-архитектуру.

### 0.4 Confirm language priority

Нужно решить:

- English-first;
- Russian + English from day one;
- Russian best-effort, benchmark later.

Это влияет на prompts, benchmark corpus и acceptance criteria.

### 0.5 Confirm shipping model

Нужно зафиксировать:

- private local tool;
- private commercial prototype;
- open-source MVP;
- closed-source MVP.

Это влияет на README, packaging, secrets strategy и issue hygiene.

### 0.6 Approve benchmark policy

До первых публичных claims надо решить, какой минимум тестов обязателен:

- локальный audio corpus;
- 30+ мин stability run;
- question detection precision sample;
- RAM measurement on target machine.

---

## 5. Phase 1: Repository Bootstrap

Это первая задача для Cursor.

### Deliverables

- Git repository initialized
- Tauri 2 + Solid.js + TypeScript scaffold
- `src-tauri/` and `src/` aligned with spec
- `prompts/` directory created
- `.gitignore`, formatter, lint config
- base `README.md`
- base `AGENTS.md`
- base `.cursor/rules/`

### Exit Criteria

- проект запускается локально;
- есть пустая, но рабочая shell-аппликация;
- структура каталогов соответствует spec;
- в репозитории нет временных или секретных файлов.

### Notes for Cursor

- не реализовывать бизнес-логику;
- не тащить лишние зависимости;
- сначала только skeleton и wiring;
- не добавлять fixed WebView2 runtime;
- не плодить глубокую вложенность директорий в MVP.

---

## 6. Phase 2: Engineering Contracts Before Features

Это второй шаг. До фич нужны контракты.

### 2.1 Database contract

Подготовить:

- initial SQLite schema;
- migration strategy;
- typed repository layer boundaries;
- seed data approach for builtin domain profiles.

### 2.2 IPC contract

Определить команды между frontend и Rust backend:

- session start / pause / stop;
- settings read / write;
- profile CRUD;
- story card CRUD;
- transcript event subscription;
- hint event subscription;
- review export.

### 2.3 Event contract

Определить типы событий:

- transcript partial;
- transcript final;
- question detected;
- hint streaming start/chunk/end;
- cost update;
- provider error;
- reconnect status;
- recording/listening/thinking state.

### 2.4 Prompt contract

Подготовить шаблоны и выходной формат:

- `classifier.md`
- `hint.md`
- `review.md`
- `practice.md`
- domain prompt files

Нужно заранее зафиксировать output format, чтобы UI и parser писались под стабильный контракт.

### Exit Criteria

- есть schema document или migration files;
- IPC и event types описаны в коде и/или документации;
- prompts существуют хотя бы как versioned placeholders;
- можно начинать писать backend и UI без двусмысленности по интерфейсам.

---

## 7. Phase 3: Local Development Infrastructure

Это подготовка окружения и операционных ограничений.

### 3.1 Tooling

- `pnpm` for frontend dependency management
- Rust stable MSVC toolchain
- cargo fmt / clippy config
- TypeScript strict mode
- basic CI for build + lint + test placeholders

### 3.2 Secrets strategy

Нужно подготовить:

- доступ к OS Credential Vault;
- интерфейс credential service;
- запрет на хранение ключей в SQLite;
- `.env.example` только для dev-only paths, без реальных секретов.

### 3.3 Logging strategy

Подготовить:

- безопасные structured logs;
- redaction policy;
- запрет на логирование API keys и сырых секретов;
- debug mode отдельно от normal mode.

### Exit Criteria

- новый разработчик может поднять проект по README;
- dev environment воспроизводим;
- секреты не текут в git и SQLite;
- есть минимальный CI smoke check.

---

## 8. Phase 4: Test Fixtures and Benchmark Inputs

Эта фаза критична, потому что без fixture-данных Cursor начнет писать код “в вакууме”.

### 4.1 Audio fixtures

Подготовить:

- 3-5 коротких тестовых аудиофрагментов;
- минимум один noisy sample;
- минимум один English sample;
- минимум один Russian sample, если русский входит в MVP.

### 4.2 Text fixtures

Подготовить:

- sample transcript chunks;
- sample interviewer questions;
- filler/noise examples;
- sample STAR cards;
- sample resume summary;
- sample domain profiles.

### 4.3 Golden outputs

Подготовить эталоны:

- expected question detection outcomes;
- expected hint format;
- expected review export structure.

### Exit Criteria

- можно писать unit/integration tests на detector, context builder и export;
- есть материал для ручной UX-проверки;
- есть база для первых benchmark runs.

---

## 9. Phase 5: UX and Copy Freeze for MVP

Cursor можно отдавать UI, только если основные copy rules уже стабильны.

### Freeze before implementation

- названия основных режимов;
- status labels: Recording / Listening / Thinking;
- provider/model badges;
- warning banners;
- compliance copy;
- pricing/cost wording;
- stop/emergency wording.

### Why this matters

Если copy не зафиксировать, Cursor будет постоянно перестраивать UI под меняющийся текст, и это создаст лишний churn.

### Exit Criteria

- есть короткий copy sheet для ключевых экранов;
- mandatory UI signals определены;
- no stealth language policy зафиксирована в правилах.

---

## 10. Phase 6: Cursor Autopilot Backlog Order

Ниже рекомендуемый порядок задач. Их не нужно скармливать одним prompt.

### Task 1. Bootstrap repo

Сделать scaffold проекта, настроить базовую структуру и tooling.

### Task 2. Implement settings + credential abstraction

Без реального провайдера, но с корректной архитектурой хранения настроек и секретов.

### Task 3. Implement profile/story/domain data layer

SQLite schema, CRUD, seed builtin domain profiles.

### Task 4. Build shell UI and navigation

Live Mode, Sidebar, Practice, Review — пока на mock data.

### Task 5. Implement transcript event pipeline with mocks

Сначала mock stream, потом реальный audio capture.

### Task 6. Integrate Deepgram streaming

WebSocket client, reconnect logic, transcript persistence.

### Task 7. Implement detector pipeline

Stage A + B fully, Stage C behind interface.

### Task 8. Integrate LiteLLM or chosen LLM path

Hint generation, Deep Think, cost tracking.

### Task 9. Implement context builder

Story cards, resume, recent Q&A, domain prompts, budget-aware packing.

### Task 10. Review mode and markdown export

Session summary, extracted questions, responses, export artifact.

### Task 11. Global hotkeys and reliability layer

Emergency stop, regenerate, deep think, always-on-top.

### Task 12. Polish and benchmark pass

RAM, latency, crash stability, prompt quality, copy cleanup.

---

## 11. What Should Be Human-Prepared Before Giving Tasks to Cursor

Это лучше сделать вручную заранее:

- final product name confirmation;
- short README positioning paragraph;
- benchmark disclosure wording;
- privacy wording;
- built-in domain profile texts;
- first 10-20 STAR cards or at least 5 realistic samples;
- sample resume summary;
- desired UI tone.

Если этого не сделать, агент заполнит пустоты generic-контентом.

---

## 12. Files to Prepare Before Autopilot

Минимальный стартовый набор:

- `README.md`
- `AGENTS.md`
- `.cursor/rules/general.mdc`
- `.cursor/rules/rust.mdc`
- `.cursor/rules/solid.mdc`
- `.cursor/rules/tauri.mdc`
- `docs/spec.md` or the current spec copied into repo
- `docs/implementation-plan.md`
- `docs/copy-sheet.md`
- `docs/benchmarks.md`
- `fixtures/transcripts/`
- `fixtures/audio/`
- `fixtures/expected/`

---

## 13. First Prompt Pack for Cursor

### Prompt A

Bootstrap the repository for InterviewForge from the provided spec.  
Do not implement provider logic yet.  
Create the project skeleton, base Tauri 2 + Solid.js app, prompts folder, README, AGENTS.md, Cursor rules, and minimal buildable structure aligned with the spec.

### Prompt B

Implement the settings and secret-management layer for InterviewForge.  
Store secrets only via Windows Credential Vault abstraction.  
Do not store API keys in SQLite.  
Create typed settings models, persistence for non-secret settings, and minimal UI for editing them.

### Prompt C

Implement the SQLite data layer and CRUD for Profile, StoryCard, Cheatsheet, DomainProfile, Session, TranscriptChunk, DetectedQuestion, AIResponse, and CostEvent according to the spec.  
Keep the structure flat and MVP-oriented.  
Do not add speculative abstractions.

---

## 14. Ready-to-Start Checklist

- [ ] MVP boundary confirmed
- [ ] LiteLLM mode chosen
- [ ] Audio scope chosen
- [ ] Language priority chosen
- [ ] Shipping model chosen
- [ ] Benchmark minimum agreed
- [ ] Repo bootstrap prompt approved
- [ ] Core rules files drafted
- [ ] Copy sheet prepared
- [ ] Test fixtures prepared

Если этот checklist не закрыт, Cursor можно запускать только на bootstrap, но не на полноценную реализацию.

