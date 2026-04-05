# InterviewForge v1.4 Final

**Implementation Specification**
**Status:** Final baseline for development
**Date:** 2026-04-03
**Target:** Windows 11 · Solo developer · AI-assisted development

---

## 0. Executive Summary

**InterviewForge** — local-first desktop-приложение, которое в реальном времени слушает интервью, распознаёт вопросы и показывает краткие подсказки, собранные из личного контекста пользователя.

> **"Второй мозг для интервью" — не AI, который отвечает за тебя, а ассистент, который помогает быстро вспомнить нужное, структурировать мысль и снизить стресс.**

**Позиционирование:**
- desktop-first, local-first, privacy-conscious
- pay-per-use (~$0.50-0.70 за сессию vs $30-150/мес у конкурентов)
- highly customizable (свои промпты, домены, модели)
- **not** a stealth / anti-detection / anti-proctoring tool
- **not** an employer-side hiring system

---

## 1. Почему продукт может выиграть

Конкуренты (Final Round AI, Verve AI, LockedIn AI, Sensei AI, Linkjob AI) сильны в общем AI-слое или polished UX, но:

| Фактор | Конкуренты | InterviewForge |
|--------|-----------|----------------|
| Стоимость | $30-150/мес подписка | ~$0.50-0.70 за сессию (в 50-300x дешевле) |
| Данные | Облачные SaaS | 100% локальное хранение |
| Кастомизация | Ограниченная | Полная: промпты, модели, домены |
| Нишевые домены | Не существует | Bitrix24, 1C, CRM-архитектура |
| Vendor lock-in | Полный | Нет: open-source, любые LLM |
| Installer | 100+ MB | ≤ 15 MB |
| RAM | 200-400 MB | ≤ 80 MB (target) |

---

## 2. Product Principles

1. **Latency > prose** — подсказка за 1.5 сек важнее красивого эссе
2. **Короткость > полнота** — 3-5 bullets, не стена текста
3. **Личный контекст > магия модели** — STAR-карточки и шпаргалки ценнее умной генерации
4. **Локальность по умолчанию** — данные на диске, API только для inference
5. **Честность claims** — все цифры либо benchmarked, либо помечены "target"
6. **Никакого stealth** — мы ассистент для подготовки, не обход контроля

---

## 3. Scope

### 3.1 MVP (v1.0)

- live transcript (streaming)
- multi-stage question detection
- AI hint panel (ОТВЕТ + СОВЕТ)
- profile / resume summary / target role
- STAR story cards
- domain profiles (behavioral, technical-crm, coding, case-study)
- cheatsheet viewer/editor
- practice mode (чат-симуляция)
- review mode + markdown export
- session history
- running cost indicator
- secrets в OS vault
- explicit recording/processing indicator
- global hotkeys

### 3.2 v1.1+ (после MVP)

- screenshot-to-vision workflow
- richer review analytics — **R02:** локальные описательные агрегаты из SQLite (покрытие подсказками, стоимость по типам событий, распределение вопросов и т.д.; без scoring и без облака); экран «Разбор» и экспорт Markdown
- STT fallback provider (Gladia)
- multilingual tuning
- retention/redaction presets — **R04:** `session.retention_mode` задаёт локальное поведение экрана «Разбор» и Markdown-экспорта (без автоочистки SQLite и без детектора ПИИ); см. [`docs/retention-presets.md`](retention-presets.md)
- inspect/debug mode — **R03:** опциональная панель «Режим диагностики Live» (состояние STT, session id, последние status/cost/hint, маршрутизация LLM из настроек, флаги ключей без значений); не телеметрия и не stealth
- release polish / first public RC — **R05:** согласованные пользовательские тексты и пустые состояния (первый запуск, настройки, Live/Практика/Разбор/База знаний), без новых крупных фич

### 3.3 Non-goals (v1.x)

- stealth mode / screen capture exclusion
- cloud sync
- multi-user collaboration
- autonomous answering (без участия человека)
- face / emotion / tone scoring
- employer-side analytics
- auto-joining calls
- mobile version
- resume builder
- auto-apply

---

## 4. Compliance & Privacy

### 4.1 Рамки использования

- Продукт для тренировок, самооценки, заметок и live-коучинга
- **Запрещено** позиционировать как: undetectable, invisible overlay, anti-screen-share, anti-proctoring
- Пользователь соблюдает правила компании/платформы и законодательство о записи

### 4.2 Privacy (честная формулировка)

> **Данные хранятся локально.** Во время работы аудио передаётся в STT-API, текст — в LLM-API, выбранные пользователем. Провайдеры имеют свои политики (SOC 2, GDPR), но данные покидают машину для обработки.

### 4.3 Что НЕ хранится в SQLite

- API keys → OS Credential Manager (Windows Credential Vault)
- OAuth tokens → OS Credential Manager
- Debug dumps с секретами → никуда

### 4.4 Mandatory UI signals

- 🔴 Recording / 🟢 Listening / 🟡 Thinking — всегда видно
- Активный provider + model — всегда видно
- Стоимость сессии — live counter
- Быстрый Stop: **Esc**

### 4.5 Локальные пресеты хранения (R04)

Четыре явных значения `retention_mode` в SQLite; влияют на **отображение** в «Разборе» и на **содержимое** скачанного Markdown, без обещания полного стирания данных на диске. Подробности и формулировки — [`docs/retention-presets.md`](retention-presets.md).

---

## 5. Technology Stack

### 5.1 Desktop: Tauri 2 (Rust + Web UI)

- Системный WebView2 Evergreen (предустановлен на Win11)
- Rust-бэкенд: аудио, WebSocket, storage, IPC
- Security: opt-in permissions/capabilities
- Stable с 02.10.2024

**Packaging:** Evergreen WebView2 — default. Fixed runtime (+~180MB) — только для constrained environments, не default path.

### 5.2 Frontend: Solid.js + TailwindCSS

- Fine-grained reactivity → идеально для streaming UI
- Лёгкий runtime, нет virtual DOM
- JSX → удобно для AI-кодера

### 5.3 Storage: SQLite + файлы

SQLite: профили, сессии, транскрипты, вопросы, AI-ответы, cost events
Файлы: markdown промпты, cheatsheets, exports

### 5.4 AI Development Stack

| Инструмент | Роль |
|-----------|------|
| Claude Code (CLI) | Agentic coding — Rust backend |
| Cursor IDE | Фронтенд (Solid.js + Tailwind) |
| GitHub | Версионирование |

---

## 6. STT Stack

### 6.1 Primary: Deepgram Nova-3

- Streaming WebSocket, partial + final transcripts
- Endpointing (VAD) + utterance_end events → сигнал для детектора
- **Цена:** $0.0077/мин streaming pay-as-you-go (Growth: $0.0065/мин)
- **WER:** 5.26% batch / 6.84% streaming (vendor benchmark, English)
- **Русский:** поддерживается; WER подтверждаем собственным тестом
- **Add-ons** (diarization и др.) тарифицируются отдельно

### 6.2 Fallback (v1.1+): Gladia

- WebSocket streaming, partial transcripts (vendor claim: <100ms partials)
- 100+ языков, code-switching
- Добавляем через STT abstraction layer после MVP

### 6.3 STT Accuracy Rule

Нельзя обещать "русский ≤5% WER" или "best on every language". Фактическое качество подтверждаем на собственном корпусе (шум, акценты, code-switch).

---

## 7. LLM Stack

### 7.1 Router: LiteLLM

Self-hosted OpenAI-compatible gateway. Даёт:
- Unified API для всех провайдеров
- Routing strategies (latency / cost / weighted)
- Fallback chains + retry с backoff
- Budget caps + cost tracking
- Observability (логирование каждого вызова)

### 7.2 Model Allocation

| Задача | Модель | Input / Output (per MTok) |
|--------|--------|--------------------------|
| Детектор вопроса (при сомнении) | **Claude Haiku 4.5** | $1.00 / $5.00 |
| Быстрая подсказка (default) | **Claude Haiku 4.5** | $1.00 / $5.00 |
| Deep Think (по кнопке) | **Claude Sonnet 4.6** | $3.00 / $15.00 |
| Vision / скриншоты (v1.1+) | **GPT-4o-mini** | $0.15 / $0.60 |
| Cheap fallback | **Gemini 2.5 Flash-Lite** | $0.10 / $0.40 |

### 7.3 Cost Estimate (60-мин сессия)

| Компонент | Расчёт | $ |
|-----------|--------|---|
| STT (Deepgram streaming) | 60 мин × $0.0077 | ~$0.46 |
| Детектор (Haiku, ~30% вызовов) | ~8 × ~250 tok | ~$0.01 |
| Подсказки (Haiku, ~25 штук) | ~25 × ~800 tok (in+out) | ~$0.06 |
| Deep Think (Sonnet, ~3 штуки) | ~3 × ~1500 tok | ~$0.05 |
| **Итого** | | **~$0.55-0.70** |

**Правильное сообщение:** "обычно менее $1 за сессию, pay-per-use вместо подписки"
**Неправильно:** "всегда $0.35" или "гарантированно дешевле всех"

### 7.4 Model Lifecycle Policy

- Все модели и тарифы = **volatile dependencies**
- Перед каждым релизом: проверить имена, цены, deprecations
- Deprecated модель → убрать из default, показать warning, документировать замену
- Per-call metadata: provider, model, tokens in/out, cost, timestamp, path type

---

## 8. Multi-Stage Question Detector

Отправлять каждую реплику в LLM — дорого, медленно, шумно. Поэтому 3 стадии:

### Stage A — Heuristics (бесплатно, мгновенно)

Анализируем:
- Знаки вопроса, вопросительные слова (что, как, почему, can you, tell me)
- Turn boundaries / endpointing events от STT
- Длина паузы после реплики
- Минимальная длина текста (отсекаем "ага", "окей")
- Speaker change signal
- Filler-only patterns ("ну вот", "так", "well...")

**Результат:** `CLEAR_QUESTION` / `CLEAR_NOT_QUESTION` / `AMBIGUOUS`

### Stage B — Light Semantic Scoring (бесплатно, ~10ms)

Для `AMBIGUOUS` случаев — простой scoring на основе:
- Наличие question intent markers
- Контекст: после длинного монолога интервьюера → скорее вопрос
- Continuation vs new topic
- Acknowledgement patterns

**Результат:** score 0.0-1.0 → threshold → `QUESTION` / `NOT_QUESTION` / `STILL_AMBIGUOUS`

### Stage C — LLM Classifier (только при сомнении)

Только `STILL_AMBIGUOUS` (ожидаемо ~15-20% случаев) → Haiku classifier:

```
Is this a question from an interviewer? Reply QUESTION or NOT.
Context: [last 3 transcript chunks]
Text: [current chunk]
```

**Цель:** ≤20% реплик доходят до LLM, остальные решаются бесплатно.

---

## 9. Context Builder

### 9.1 Sources (по приоритету)

1. Directly relevant STAR story cards (по тегам / semantic match)
2. Active domain profile (system prompt)
3. Target role + company context
4. Last 3-5 Q&A pairs (conversation memory)
5. Cheatsheet fragments (если релевантны)
6. Resume summary

### 9.2 Budget Discipline

**Нельзя:**
- Лить весь resume в каждый вызов
- Отправлять полный transcript в LLM
- Тащить всю session history в fast-hint path

**Нужно:**
- Budget-aware packing: ~2000 токенов контекста для fast hint, ~4000 для Deep Think
- Deterministic truncation (от конца, с сохранением последнего Q&A)
- Relevance-first: лучше 2 точных story cards чем 10 generic

---

## 10. Prompting Strategy

### 10.1 Prompt Templates

| Файл | Назначение |
|------|-----------|
| `classifier.md` | Question detection (Stage C) |
| `hint.md` | Combined ANSWER + ADVICE (dual-layer в одном вызове) |
| `review.md` | Human-facing review / export notes (not injected into LLM today; export template is code) |
| `practice.md` | Human-facing Practice mode notes (hints use domain + `hint.md`, same as Live) |
| `behavioral.md` | Domain: HR/Behavioral |
| `technical-crm.md` | Domain: Bitrix24/1C/CRM |
| `coding.md` | Domain: Live coding |
| `case-study.md` | Domain: Business cases |

### 10.2 Output Contract (Live Mode)

```
[TYPE] Behavioral | Technical | Case | Clarification | Coding

[ANSWER]
• bullet 1
• bullet 2
• bullet 3

[ADVICE]
One short coaching line about delivery
```

### 10.3 Prompt Rules

- Короткие, readable выводы — не эссе
- Приоритет: личный опыт пользователя > generic примеры
- Не выдумывать метрики и факты
- Structured speaking > verbose prose
- Explicit grounding: если использована story card — пометить

---

## 11. System Architecture

```
System Audio (WASAPI loopback)
    ↓
Rust Audio Capture Layer
    ↓
STT Streaming Client (Deepgram WebSocket)
    ↓
Transcript Event Bus
    ├──→ UI: TranscriptPanel (Solid.js store)
    ├──→ SQLite: TRANSCRIPT_CHUNK
    └──→ Question Detector (Stage A → B → C)
              ↓
         Context Builder (stories + domain + resume + recent Q&A)
              ↓
          LLM Router (LiteLLM → Haiku / Sonnet)
              ↓
     Streaming Response → UI: HintPanel
              ↓
      Cost Meter → SQLite: COST_EVENT
              ↓ (on End Session)
      Review Pipeline → SQLite: REPORT + EXPORT_ARTIFACT
```

### 11.1 Subsystem Responsibilities

**Rust Backend:** audio capture, STT client, LLM client (via LiteLLM), question detector (heuristics + scoring), context builder, SQLite persistence, OS credential access, cost metering, export generation, IPC commands

**Solid.js Frontend:** live mode UI, settings, profile/story CRUD, practice chat, review mode, session history, transparency indicators (recording state, provider, cost)

**LiteLLM (separate process or embedded):** model routing, fallback chains, retry, budget caps, cost logging

---

## 12. Data Model

```mermaid
erDiagram
    PROFILE ||--o{ STORY_CARD : has
    PROFILE ||--o{ CHEATSHEET : has
    PROFILE ||--o{ SESSION : owns
    DOMAIN_PROFILE ||--o{ SESSION : selected_for
    SESSION ||--o{ TRANSCRIPT_CHUNK : contains
    SESSION ||--o{ DETECTED_QUESTION : extracts
    DETECTED_QUESTION ||--o{ AI_RESPONSE : generates
    SESSION ||--o{ COST_EVENT : records

    PROFILE {
      string id PK
      string name
      string resume_summary
      string target_role
      string target_company
      string primary_language
      datetime created_at
      datetime updated_at
    }

    STORY_CARD {
      string id PK
      string profile_id FK
      string title
      string situation
      string task
      string action
      string result
      string tags
      int importance
      datetime updated_at
    }

    CHEATSHEET {
      string id PK
      string profile_id FK
      string title
      string markdown_path
      datetime updated_at
    }

    DOMAIN_PROFILE {
      string id PK
      string name
      string prompt_path
      string description
      bool is_builtin
    }

    SESSION {
      string id PK
      string profile_id FK
      string domain_profile_id FK
      string status
      string retention_mode
      datetime started_at
      datetime ended_at
      string notes
      string tags
    }

    TRANSCRIPT_CHUNK {
      string id PK
      string session_id FK
      string speaker
      string text
      float start_sec
      float end_sec
      bool is_partial
      datetime created_at
    }

    DETECTED_QUESTION {
      string id PK
      string session_id FK
      string transcript_chunk_id FK
      string normalized_text
      string question_type
      float confidence
      string detection_stage
      datetime created_at
    }

    AI_RESPONSE {
      string id PK
      string detected_question_id FK
      string provider
      string model
      string answer_text
      string advice_text
      bool is_deep_think
      int prompt_tokens
      int completion_tokens
      float estimated_cost_usd
      datetime created_at
    }

    COST_EVENT {
      string id PK
      string session_id FK
      string provider
      string model
      string event_type
      float amount_usd
      datetime created_at
    }
```

---

## 13. UX Specification

### 13.1 Live Mode Window

**Default:** ~400×600px, resizable, always-on-top toggle, dark theme

**Transcript Zone (верх, ~35%):**
- Live transcript с partial→final transitions
- Вопросы: жёлтый highlight + тип (Behavioral/Technical/Case)
- Авто-скролл

**Hint Zone (центр, ~50%):**
- `[TYPE]` badge
- `[ANSWER]` — 3-5 bullets, streaming appearance
- `[ADVICE]` — 1 строка курсивом
- 🔄 Regenerate / 🧠 Deep Think
- Model/provider mini-badge

**Control Bar (низ, ~15%):**
- ▶ Start / ⏸ Pause / ⏹ End Session
- 🔴/🟢/🟡 Status indicator
- 💰 Cost: $0.12
- 🔌 Provider: Haiku 4.5

### 13.2 Sidebar

- Profile (resume, role, company)
- Story Cards (STAR CRUD + tags)
- Cheatsheet (markdown editor)
- Domain Profile selector
- Session History
- Settings

### 13.3 Practice Mode

Чат без аудио: задай вопрос → получи подсказку в формате [ANSWER]+[ADVICE]. Для тренировки, настройки промптов и domain profiles перед реальным интервью.

### 13.4 Review Mode

После End Session:
- Full transcript (с highlighted вопросами)
- Extracted questions + AI drafts
- Notes / tags (ручные)
- Cost summary
- Export → markdown

### 13.5 Global Hotkeys

| Hotkey | Action |
|--------|--------|
| `Ctrl+Shift+S` | Start/Stop session |
| `Ctrl+Shift+D` | Deep Think (текущий вопрос) |
| `Ctrl+Shift+R` | Regenerate hint |
| `Esc` | Emergency stop |
| `Ctrl+Shift+H` | Toggle always-on-top |

---

## 14. Reliability & Failure Handling

### 14.1 Failure Modes

| Failure | UX Response |
|---------|-------------|
| STT disconnect | Yellow banner "Reconnecting...", auto-retry 3x, then manual |
| LLM timeout | "Provider slow, retrying..." → fallback model if configured |
| Network lost | Pause session, show status, resume on reconnect |
| Rate limit | Backoff + show "Rate limited, waiting..." |
| Invalid credentials | Red alert + link to Settings |
| Empty transcript burst | Ignore silently, don't trigger detector |

### 14.2 Retry Policy

- Transient errors: 3 retries, exponential backoff (1s → 2s → 4s)
- Circuit breaker: after 5 consecutive failures → stop trying, notify user
- No silent infinite loops — ever

---

## 15. Performance Targets

Все цифры — **targets until benchmarked**.

| Metric | Target | Notes |
|--------|--------|-------|
| Partial transcript onset | < 500ms | От начала речи до первого partial в UI |
| Hint after clear question | < 1.5s (p50) | Streaming — первые bullets появляются |
| Deep Think | < 4s (p50) | Sonnet, более полный ответ |
| Idle RAM | ≤ 80 MB | Tauri + WebView2, без активной сессии |
| Active session RAM | ≤ 150 MB | С буферами транскрипта и WebSocket |
| Installer size | ≤ 15 MB | Без fixed WebView2 runtime |
| Session crash-free | > 99% | На стабильном интернете |

### Benchmark Policy

Перед публикацией любых цифр — собственный тест на корпусе:
- Noisy interview audio (mic + speakers)
- Russian + English + code-switching
- Behavioral vs technical vs coding questions
- 30+ мин сессии (stability test)

---

## 16. Project Structure

```
interviewforge/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs              # Entry + Tauri setup
│   │   ├── commands.rs          # IPC command handlers
│   │   ├── audio.rs             # WASAPI loopback capture
│   │   ├── stt.rs               # Deepgram WebSocket client
│   │   ├── llm.rs               # HTTP client → LiteLLM
│   │   ├── detector.rs          # 3-stage question detection
│   │   ├── context.rs           # Context builder + budget packing
│   │   ├── db.rs                # SQLite schema + queries
│   │   ├── credentials.rs       # OS Credential Vault
│   │   ├── cost.rs              # Cost metering
│   │   └── export.rs            # Markdown export
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/
│   ├── App.tsx                  # Root + routing
│   ├── components/
│   │   ├── TranscriptPanel.tsx
│   │   ├── HintPanel.tsx
│   │   ├── Controls.tsx
│   │   ├── Sidebar.tsx
│   │   ├── ProfileEditor.tsx
│   │   ├── StoryCards.tsx
│   │   ├── CheatsheetEditor.tsx
│   │   ├── PracticeChat.tsx
│   │   ├── ReviewReport.tsx
│   │   ├── SessionHistory.tsx
│   │   ├── CostIndicator.tsx
│   │   └── StatusBar.tsx        # Recording + provider + privacy
│   ├── stores/
│   │   ├── session.ts
│   │   ├── settings.ts
│   │   ├── knowledge.ts
│   │   └── review.ts
│   └── styles/
│       └── globals.css
├── prompts/
│   ├── classifier.md
│   ├── hint.md                  # Combined ANSWER + ADVICE
│   ├── review.md
│   ├── practice.md
│   ├── behavioral.md
│   ├── technical-crm.md
│   ├── coding.md
│   └── case-study.md
├── package.json
├── vite.config.ts
└── README.md
```

**Принцип:** flat > nested для MVP. Один файл на модуль. Разбивать на под-директории только когда файл превышает ~300 строк.

---

## 17. Development Plan

### Phase 1 — Foundation (1-2 недели)

**Scope:** Tauri shell + Solid.js layout + SQLite + credential vault + settings + profile CRUD + prompt loading

**Exit criteria:**
- App запускается на Win11
- Settings persist (включая API keys в OS vault)
- Profile CRUD работает
- Базовая навигация между mode'ами

### Phase 2 — Audio + Transcript (1 неделя)

**Scope:** WASAPI loopback → Deepgram WebSocket → live transcript в UI

**Exit criteria:**
- Стабильная 30+ мин сессия без крашей
- Reconnect path при обрыве STT
- Transcript сохраняется в SQLite
- Recording/processing indicator виден

### Phase 3 — Detector + Hints (1-2 недели)

**Scope:** 3-stage detector + LiteLLM integration + HintPanel + cost meter

**Exit criteria:**
- Детектор ловит вопросы с приемлемым precision (minimal false positives)
- Hint [ANSWER]+[ADVICE] появляется streaming
- Deep Think работает по кнопке/хоткею
- Cost events логируются

### Phase 4 — Knowledge Layer (1 неделя)

**Scope:** Story cards CRUD + domain profiles + cheatsheet + context builder

**Exit criteria:**
- Hints используют личный контекст (видно в ответах)
- Смена domain profile меняет поведение
- Story cards по тегам подтягиваются к вопросам

### Phase 5 — Review + Polish (1 неделя)

**Scope:** Practice mode + Review mode + markdown export + session history + hotkeys + stability

**Exit criteria:**
- Полный цикл end-to-end: prep → live → review
- Export в markdown читаемый
- Hotkeys работают глобально
- Нет crashей на типичном use case

---

## 18. Release Checklist (v1.0)

**Product:**
- [ ] Live transcript usable
- [ ] Detector: не шумит на filler, ловит реальные вопросы
- [ ] Hints: concise, grounded, useful
- [ ] Practice mode works
- [ ] Review + export works
- [ ] Hotkeys responsive

**Security:**
- [ ] Secrets only in OS vault
- [ ] No secret leakage in logs/exports
- [ ] Minimal Tauri permissions

**Trust / Transparency:**
- [ ] Recording state visible
- [ ] Provider/model visible
- [ ] Cost indicator live
- [ ] No stealth language anywhere (UI, README, docs)

**Providers:**
- [ ] Pricing rechecked against official pages
- [ ] No deprecated models in defaults
- [ ] Estimated cost ≈ actual invoices
- [ ] Fallback behavior documented

---

## 19. Verification Snapshot

Vendor-зависимые факты проверены на 2026-04-03:

| Item | Verified |
|------|----------|
| Claude Haiku 4.5 | $1/$5 per MTok — claude-haiku-4-5-20251001 |
| Claude Sonnet 4.6 | $3/$15 per MTok — claude-sonnet-4-6 |
| GPT-4o-mini | $0.15/$0.60 per MTok |
| Gemini 2.5 Flash-Lite | $0.10/$0.40 per MTok (2.0 Flash deprecated 2026-06-01) |
| Deepgram Nova-3 streaming | $0.0077/min pay-as-you-go |
| Tauri 2.0 stable | Since 2024-10-02 |
| WebView2 Evergreen | Preinstalled on Win11 |

**При следующем релизе — перепроверить все строки выше.**

---

**End of InterviewForge v1.4 Final**
