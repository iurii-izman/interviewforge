# hint

Шаблон для live-подсказки (ANSWER + ADVICE в одном ответе модели).

Ожидаемый **вывод** модели (см. `docs/spec.md` §10.2):

```
[TYPE] Behavioral | Technical | Case | Clarification | Coding

[ANSWER]
• bullet 1
• bullet 2

[ADVICE]
One short coaching line about delivery
```

На фронтенде разбор выполняет `parseHintOutput` (`src/hintOutputParse.ts`); битый вывод не роняет UI — смотрите массив `issues`.
