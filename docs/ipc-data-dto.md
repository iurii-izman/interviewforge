# IPC: данные SQLite (DTO и команды)

Соглашения:

- Имена **команд** в `invoke()` — как в Rust (`snake_case`), например `list_profiles`.
- Поля **аргументов и ответов** — **camelCase** в JSON (см. `#[serde(rename_all = "camelCase")]` в `src-tauri/src/ipc_data.rs` и типы в `src/contracts.ts`).
- Ошибки бэкенда: `Result<_, UiError>` → JSON с полями `code` и `message` (см. `UiError` в `commands.rs`).

Типы ниже даны в форме TypeScript; в Rust они соответствуют `*Dto` в `ipc_data.rs`.

---

## Общие типы

```ts
type ProfileDto = {
  id: string;
  name: string;
  resumeSummary: string;
  targetRole: string;
  targetCompany: string;
  primaryLanguage: string; // "ru" | "en"
  createdAt: string;
  updatedAt: string;
};

type NewProfileDto = Omit<ProfileDto, "id" | "createdAt" | "updatedAt">;

type StoryCardDto = {
  id: string;
  profileId: string;
  title: string;
  situation: string;
  task: string;
  action: string;
  result: string;
  tags: string;
  importance: number;
  updatedAt: string;
};

type NewStoryCardDto = Omit<StoryCardDto, "id" | "updatedAt">;

type CheatsheetDto = {
  id: string;
  profileId: string;
  title: string;
  markdownPath: string;
  updatedAt: string;
};

type NewCheatsheetDto = Omit<CheatsheetDto, "id" | "updatedAt">;

type DomainProfileDto = {
  id: string;
  name: string;
  promptPath: string;
  description: string;
  isBuiltin: boolean;
};

type NewDomainProfileDto = Omit<DomainProfileDto, "id" | "isBuiltin">;

type SessionDto = {
  id: string;
  profileId: string;
  domainProfileId: string;
  status: string; // draft | live | paused | ended
  retentionMode: string;
  startedAt: string;
  endedAt: string | null;
  notes: string;
  tags: string;
};

type CreateSessionDraftDto = Pick<SessionDto, "profileId" | "domainProfileId">;
```

---

## Команды

| Команда | Аргументы `invoke` | Возврат |
|--------|---------------------|---------|
| `list_profiles` | нет | `ProfileDto[]` |
| `get_profile` | `{ id: string }` | `ProfileDto \| null` |
| `create_profile` | `NewProfileDto` | `string` (id) |
| `update_profile` | `ProfileDto` | `null` |
| `delete_profile` | `{ id: string }` | `null` |
| `list_story_cards` | `{ profileId: string }` | `StoryCardDto[]` |
| `get_story_card` | `{ id: string }` | `StoryCardDto \| null` |
| `create_story_card` | `NewStoryCardDto` | `string` (id) |
| `update_story_card` | `StoryCardDto` | `null` |
| `delete_story_card` | `{ id: string }` | `null` |
| `list_cheatsheets` | `{ profileId: string }` | `CheatsheetDto[]` |
| `get_cheatsheet` | `{ id: string }` | `CheatsheetDto \| null` |
| `create_cheatsheet` | `NewCheatsheetDto` | `string` (id) |
| `update_cheatsheet` | `CheatsheetDto` | `null` |
| `delete_cheatsheet` | `{ id: string }` | `null` |
| `list_domain_profiles` | нет | `DomainProfileDto[]` |
| `create_domain_profile_custom` | `NewDomainProfileDto` | `string` (id) |
| `delete_domain_profile_custom` | `{ id: string }` | `boolean` (`false` если встроенный или не найден) |
| `create_session_draft` | `CreateSessionDraftDto` | `string` (id сессии) |
| `list_sessions_for_profile` | `{ profileId: string }` | `SessionDto[]` |

---

## Поведение, важное для UI

- `update_profile` / `update_story_card` / `update_cheatsheet`: сервер сам выставляет `updatedAt` (и сохраняет `createdAt` у профиля); клиент может передавать старые метки времени — они будут перезаписаны там, где это заложено в `data_commands` / `ipc_data`.
- `delete_domain_profile_custom` удаляет только строки с `is_builtin = 0`.
- `create_session_draft` создаёт сессию со статусом `draft`, `retentionMode: "default"`, пустыми `notes` и `tags`.

---

## Расширение DTO (следующие вехи)

Для стриминга и live mode ожидаются отдельные типы событий (каналы) и, при необходимости, усечённые DTO для списков. Текущий набор намеренно совпадает с таблицами SQLite без лишних абстракций.

Чтение markdown-промптов из `prompts/` — отдельные команды без SQLite; см. `docs/prompts-ipc.md`.
