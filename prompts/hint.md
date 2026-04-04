# hint

Шаблон для live-подсказки (ANSWER + ADVICE в одном ответе модели).

Бэкенд (Milestones 10–11) передаёт в пользовательском сообщении собранный контекст: профиль, релевантные STAR-карточки, недавние Q&A сессии, хвост финального транскрипта и текущий вопрос (см. `docs/context-builder.md`). Этот файл задаёт стиль и контракт вывода.

Ожидаемый **вывод** модели (см. `docs/spec.md`, раздел 10.2):

```
[TYPE] Behavioral | Technical | Case | Clarification | Coding

[ANSWER]
• bullet 1
• bullet 2

[ADVICE]
One short coaching line about delivery
```

На фронтенде разбор выполняет `parseHintOutput` (`src/hintOutputParse.ts`); битый вывод не роняет UI — смотрите массив `issues`.
