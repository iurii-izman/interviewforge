# Hint output parse fixtures

Текстовые примеры для проверки `parseHintOutput` (`src/hintOutputParse.ts`) и регрессий при изменении контракта из `docs/spec.md` §10.2.

| Файл | Назначение |
|------|------------|
| `valid-full.txt` | Все три секции, эталонный контракт |
| `missing-advice.txt` | Нет `[ADVICE]` — частичный разбор + issue |
| `leading-junk.txt` | Текст до `[TYPE]` — issue `LEADING_CONTENT` |
| `duplicate-sections.txt` | Повторные секции — первые значимые, дубликаты с issue |

Ожидаемые поля парсера: `typeLabel`, `answer`, `advice`, `issues[]` с кодами из `docs/prompt-output-contract.md`.
