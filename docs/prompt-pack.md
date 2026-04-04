# Prompt pack (repo-local)

Источник правды по **сборке в runtime**: `src-tauri/src/llm_commands.rs`, `src-tauri/src/context_builder.rs`, `docs/context-builder.md`. Список встроенных доменов: `src-tauri/src/db/mod.rs` (`seed_builtin_domain_profiles`).

## Файлы в `prompts/`

| Файл | Роль в продукте |
|------|-----------------|
| `hint.md` | Общий контракт live-подсказки: `[TYPE]` / `[ANSWER]` / `[ADVICE]`; всегда добавляется к домену в system. |
| `classifier.md` | Stage C: классификация строки транскрипта (`QUESTION` / `NOT`). |
| `behavioral.md` | Встроенный домен **Behavioral** → путь в БД `prompts/behavioral.md`. |
| `technical-crm.md` | Встроенный домен **Technical CRM**. |
| `coding.md` | Встроенный домен **Coding**. |
| `case-study.md` | Встроенный домен **Case study**. |
| `practice.md` | **Справка для людей**: как устроена Практика; в LLM **не** подставляется. |
| `review.md` | **Справка для людей**: разбор и экспорт; в LLM **не** подставляется (экспорт — `review_markdown.rs`). |

Кастомные домены пользователя ссылаются на другие `.md` в `prompts/` (basename из `domain_profile.prompt_path`).

## Сборка system-сообщения для hint

```
<тело файла домена>

---
Инструкции live-подсказки (hint.md):
<содержимое hint.md>
```

Пользовательское сообщение собирает `context_builder` (профиль, STAR, недавние Q&A, хвост транскрипта, текущий вопрос).

## Редакция и проверка

- Контракт парсера: `docs/prompt-output-contract.md`, `src/hintOutputParse.ts`.
- Детерминированные проверки: `pnpm promptfoo:eval`, `pnpm promptfoo:eval:full`, `pnpm prompt:check` (маркеры и отсутствие placeholder-текста).
- Внешние копии prompt-pack (OneDrive и т.д.) могут использоваться как **идеи**, но не переопределяют репозиторий и контракты в коде.
