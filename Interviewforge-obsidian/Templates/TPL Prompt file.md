# Prompt file draft — {{title}}

Date: {{date}}  
Target file in repo (when promoted): `prompts/____.md`

> Shipped prompt text lives only in **`prompts/*.md`** in git. This note is scaffolding before you paste into the repo and run checks.

## Role

What this prompt does (hint domain, classifier, etc.):

## User / system sections (outline)

- Fixed instructions:
- Variables the app injects (do not rename without code change):

## Output contract

Live hint prompts must preserve parser markers unless spec + parser + tests change together:

- `[TYPE]`
- `[ANSWER]`
- `[ADVICE]`

See [`docs/prompt-output-contract.md`](../../docs/prompt-output-contract.md).

## Draft body

```markdown

```

## Checks before merge

- [ ] `pnpm prompt:check`
- [ ] `pnpm promptfoo:eval` (compact); `pnpm promptfoo:eval:full` if multiple domains touched
- [ ] Update `docs/prompt-pack.md` if assembly/roles changed
- [ ] Update Promptfoo / fixtures if contract or domains changed

## Promotion

Copy the final markdown into the target `prompts/*.md` via editor/PR; keep this vault note as history or delete to avoid drift.

Eval layout: [`docs/promptfoo-suites.md`](../../docs/promptfoo-suites.md).
