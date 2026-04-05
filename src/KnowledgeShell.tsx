import { createEffect, createMemo, createSignal, For, onMount, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type {
  CheatsheetDto,
  DomainProfileDto,
  NewCheatsheetDto,
  NewDomainProfileDto,
  NewProfileDto,
  NewStoryCardDto,
  ProfileDto,
  SessionDto,
  StoryCardDto,
} from "./contracts";
import { errorMessage } from "./contracts";
import {
  normalizeRetentionMode,
  retentionPresetLabel,
  RETENTION_PRESET_IDS,
  type RetentionPresetId,
} from "./retentionPolicy";

function emptyNewProfile(): NewProfileDto {
  return {
    name: "Новый профиль",
    resumeSummary: "",
    targetRole: "",
    targetCompany: "",
    primaryLanguage: "ru",
  };
}

export default function KnowledgeShell() {
  const [loading, setLoading] = createSignal(true);
  const [error, setError] = createSignal<string | null>(null);
  const [banner, setBanner] = createSignal<string | null>(null);

  const [profiles, setProfiles] = createSignal<ProfileDto[]>([]);
  const [selectedProfileId, setSelectedProfileId] = createSignal<string | null>(null);
  const [domains, setDomains] = createSignal<DomainProfileDto[]>([]);

  const [storyCards, setStoryCards] = createSignal<StoryCardDto[]>([]);
  const [cheatsheets, setCheatsheets] = createSignal<CheatsheetDto[]>([]);
  const [sessions, setSessions] = createSignal<SessionDto[]>([]);

  const [draftDomainId, setDraftDomainId] = createSignal<string>("");
  const [draftRetentionMode, setDraftRetentionMode] = createSignal<RetentionPresetId>("default");

  const [storySel, setStorySel] = createSignal<string | null>(null);
  const [sheetSel, setSheetSel] = createSignal<string | null>(null);

  const [customDomainName, setCustomDomainName] = createSignal("");
  const [customDomainPath, setCustomDomainPath] = createSignal("");
  const [customDomainDesc, setCustomDomainDesc] = createSignal("");

  const selectedProfile = createMemo(() => {
    const id = selectedProfileId();
    if (!id) {
      return null;
    }
    return profiles().find((p) => p.id === id) ?? null;
  });

  const selectedStory = createMemo(() => {
    const id = storySel();
    if (!id) {
      return null;
    }
    return storyCards().find((s) => s.id === id) ?? null;
  });

  const selectedSheet = createMemo(() => {
    const id = sheetSel();
    if (!id) {
      return null;
    }
    return cheatsheets().find((s) => s.id === id) ?? null;
  });

  async function refreshProfiles() {
    const list = await invoke<ProfileDto[]>("list_profiles");
    setProfiles(list);
    return list;
  }

  async function refreshDomains() {
    const list = await invoke<DomainProfileDto[]>("list_domain_profiles");
    setDomains(list);
    if (!draftDomainId() && list.length > 0) {
      const builtin = list.find((d) => d.isBuiltin);
      setDraftDomainId((builtin ?? list[0]).id);
    }
    return list;
  }

  async function loadChildRows(profileId: string) {
    const [stories, sheets, sess] = await Promise.all([
      invoke<StoryCardDto[]>("list_story_cards", { profileId }),
      invoke<CheatsheetDto[]>("list_cheatsheets", { profileId }),
      invoke<SessionDto[]>("list_sessions_for_profile", { profileId }),
    ]);
    setStoryCards(stories);
    setCheatsheets(sheets);
    setSessions(sess);
    setStorySel(stories[0]?.id ?? null);
    setSheetSel(sheets[0]?.id ?? null);
  }

  onMount(async () => {
    setLoading(true);
    setError(null);
    try {
      await refreshDomains();
      const list = await refreshProfiles();
      if (list.length > 0) {
        setSelectedProfileId(list[0].id);
        await loadChildRows(list[0].id);
      }
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setLoading(false);
    }
  });

  async function onSelectProfile(id: string) {
    setSelectedProfileId(id);
    setError(null);
    try {
      await loadChildRows(id);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onCreateProfile() {
    setError(null);
    setBanner(null);
    try {
      const dto = emptyNewProfile();
      const id = await invoke<string>("create_profile", { dto });
      await refreshProfiles();
      setSelectedProfileId(id);
      await loadChildRows(id);
      setBanner("Профиль создан.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onSaveProfile(p: ProfileDto) {
    setError(null);
    setBanner(null);
    try {
      await invoke("update_profile", { dto: p });
      await refreshProfiles();
      setBanner("Профиль сохранён.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onDeleteProfile(id: string) {
    if (!confirm("Удалить профиль и связанные сессии?")) {
      return;
    }
    setError(null);
    setBanner(null);
    try {
      await invoke("delete_profile", { id });
      const list = await refreshProfiles();
      if (list.length === 0) {
        setSelectedProfileId(null);
        setStoryCards([]);
        setCheatsheets([]);
        setSessions([]);
      } else {
        const next = list[0].id;
        setSelectedProfileId(next);
        await loadChildRows(next);
      }
      setBanner("Профиль удалён.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onCreateStory() {
    const pid = selectedProfileId();
    if (!pid) {
      return;
    }
    setError(null);
    try {
      const dto: NewStoryCardDto = {
        profileId: pid,
        title: "Новая STAR-карточка",
        situation: "",
        task: "",
        action: "",
        result: "",
        tags: "",
        importance: 0,
      };
      const id = await invoke<string>("create_story_card", { dto });
      await loadChildRows(pid);
      setStorySel(id);
      setBanner("Карточка добавлена.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onSaveStory(s: StoryCardDto) {
    const pid = selectedProfileId();
    if (!pid) {
      return;
    }
    setError(null);
    try {
      await invoke("update_story_card", { dto: s });
      await loadChildRows(pid);
      setBanner("Карточка сохранена.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onDeleteStory(id: string) {
    const pid = selectedProfileId();
    if (!pid) {
      return;
    }
    setError(null);
    try {
      await invoke("delete_story_card", { id });
      await loadChildRows(pid);
      setStorySel(null);
      setBanner("Карточка удалена.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onCreateSheet() {
    const pid = selectedProfileId();
    if (!pid) {
      return;
    }
    setError(null);
    try {
      const dto: NewCheatsheetDto = {
        profileId: pid,
        title: "Шпаргалка",
        markdownPath: "cheatsheets/notes.md",
      };
      const id = await invoke<string>("create_cheatsheet", { dto });
      await loadChildRows(pid);
      setSheetSel(id);
      setBanner("Шпаргалка добавлена.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onSaveSheet(s: CheatsheetDto) {
    const pid = selectedProfileId();
    if (!pid) {
      return;
    }
    setError(null);
    try {
      await invoke("update_cheatsheet", { dto: s });
      await loadChildRows(pid);
      setBanner("Шпаргалка сохранена.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onDeleteSheet(id: string) {
    const pid = selectedProfileId();
    if (!pid) {
      return;
    }
    setError(null);
    try {
      await invoke("delete_cheatsheet", { id });
      await loadChildRows(pid);
      setSheetSel(null);
      setBanner("Шпаргалка удалена.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onAddCustomDomain() {
    setError(null);
    try {
      const dto: NewDomainProfileDto = {
        name: customDomainName(),
        promptPath: customDomainPath(),
        description: customDomainDesc(),
      };
      await invoke<string>("create_domain_profile_custom", { dto });
      setCustomDomainName("");
      setCustomDomainPath("");
      setCustomDomainDesc("");
      await refreshDomains();
      setBanner("Пользовательский домен добавлен.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onDeleteCustomDomain(id: string) {
    setError(null);
    try {
      const ok = await invoke<boolean>("delete_domain_profile_custom", { id });
      if (!ok) {
        setError("Нельзя удалить встроенный домен или запись не найдена.");
        return;
      }
      await refreshDomains();
      setBanner("Домен удалён.");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function onCreateSessionDraft() {
    const pid = selectedProfileId();
    const dom = draftDomainId();
    if (!pid || !dom) {
      setError("Выберите профиль и домен.");
      return;
    }
    setError(null);
    try {
      await invoke<string>("create_session_draft", {
        dto: {
          profileId: pid,
          domainProfileId: dom,
          retentionMode: draftRetentionMode(),
        },
      });
      await loadChildRows(pid);
      setBanner("Черновик сессии создан (статус draft).");
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <section class="shell">
      <h2 class="shell-heading">База знаний</h2>
      <p class="shell-lead">
        Здесь задаётся контекст для подсказок: профиль, STAR-карточки, шпаргалки и домен. Для Live и Практики нужен хотя бы
        один <strong>профиль</strong> и <strong>черновик сессии</strong> (блок ниже). Данные — в локальной SQLite; ключи API
        только в хранилище учётных данных Windows.
      </p>

      <Show when={loading()}>
        <p class="settings-muted">Загрузка…</p>
      </Show>

      <Show when={!loading()}>
        <Show when={error()}>
          <p class="banner banner-err" role="alert">
            {error()}
          </p>
        </Show>
        <Show when={banner()}>
          <p class="banner banner-ok" role="status">
            {banner()}
          </p>
        </Show>

        <div class="shell-grid">
          <div class="shell-col">
            <h3 class="shell-sub">Профили</h3>
            <div class="shell-row">
              <button data-testid="knowledge-create-profile" type="button" class="btn-primary" onClick={onCreateProfile}>
                Новый профиль
              </button>
            </div>
            <ul class="shell-list">
              <For each={profiles()}>
                {(p) => (
                  <li>
                    <button
                      type="button"
                      data-testid={`knowledge-profile-select-${p.id}`}
                      class={`shell-list-btn ${selectedProfileId() === p.id ? "is-active" : ""}`}
                      onClick={() => onSelectProfile(p.id)}
                    >
                      {p.name}
                    </button>
                  </li>
                )}
              </For>
            </ul>
            <Show when={selectedProfile()}>
              {(p) => (
                <ProfileEditor
                  profile={p()}
                  onSave={onSaveProfile}
                  onDelete={() => onDeleteProfile(p().id)}
                />
              )}
            </Show>
          </div>

          <div class="shell-col">
            <h3 class="shell-sub">STAR-карточки</h3>
            <Show
              when={selectedProfileId()}
              fallback={<p class="settings-muted">Выберите профиль.</p>}
            >
            <div class="shell-row">
                <button data-testid="knowledge-create-story" type="button" class="shell-btn-add" onClick={onCreateStory}>
                  Добавить карточку
                </button>
              </div>
              <ul class="shell-list shell-list-compact">
                <For each={storyCards()}>
                  {(s) => (
                    <li>
                      <button
                      type="button"
                        data-testid={`knowledge-story-select-${s.id}`}
                        class={`shell-list-btn ${storySel() === s.id ? "is-active" : ""}`}
                        onClick={() => setStorySel(s.id)}
                      >
                        {s.title}
                      </button>
                    </li>
                  )}
                </For>
              </ul>
              <Show when={selectedStory()}>
                {(s) => (
                  <StoryEditor story={s()} onSave={onSaveStory} onDelete={() => onDeleteStory(s().id)} />
                )}
              </Show>
            </Show>
          </div>

          <div class="shell-col">
            <h3 class="shell-sub">Шпаргалки</h3>
            <Show
              when={selectedProfileId()}
              fallback={<p class="settings-muted">Выберите профиль.</p>}
            >
              <div class="shell-row">
                <button data-testid="knowledge-create-sheet" type="button" class="shell-btn-add" onClick={onCreateSheet}>
                  Добавить шпаргалку
                </button>
              </div>
              <ul class="shell-list shell-list-compact">
                <For each={cheatsheets()}>
                  {(s) => (
                    <li>
                      <button
                      type="button"
                        data-testid={`knowledge-sheet-select-${s.id}`}
                        class={`shell-list-btn ${sheetSel() === s.id ? "is-active" : ""}`}
                        onClick={() => setSheetSel(s.id)}
                      >
                        {s.title}
                      </button>
                    </li>
                  )}
                </For>
              </ul>
              <Show when={selectedSheet()}>
                {(s) => (
                  <SheetEditor sheet={s()} onSave={onSaveSheet} onDelete={() => onDeleteSheet(s().id)} />
                )}
              </Show>
            </Show>
          </div>
        </div>

        <div class="shell-block">
          <h3 class="shell-sub">Домены</h3>
          <ul class="domain-list">
            <For each={domains()}>
              {(d) => (
                <li class="domain-item">
                  <span class="domain-name">{d.name}</span>
                  <span class="domain-meta">
                    {d.isBuiltin ? "встроенный" : "пользовательский"} · {d.promptPath}
                  </span>
                  <Show when={!d.isBuiltin}>
                    <button type="button" class="btn-secondary shell-btn-tiny" onClick={() => onDeleteCustomDomain(d.id)}>
                      Удалить
                    </button>
                  </Show>
                </li>
              )}
            </For>
          </ul>
          <div class="shell-custom-domain">
            <span class="field-label">Новый пользовательский домен</span>
            <input
              class="field-input"
              placeholder="Название"
              value={customDomainName()}
              onInput={(ev) => setCustomDomainName(ev.currentTarget.value)}
            />
            <input
              class="field-input"
              placeholder="Путь к промпту, напр. prompts/custom.md"
              value={customDomainPath()}
              onInput={(ev) => setCustomDomainPath(ev.currentTarget.value)}
            />
            <input
              class="field-input"
              placeholder="Описание"
              value={customDomainDesc()}
              onInput={(ev) => setCustomDomainDesc(ev.currentTarget.value)}
            />
            <button type="button" class="btn-primary" onClick={onAddCustomDomain}>
              Добавить домен
            </button>
          </div>
        </div>

        <div class="shell-block">
          <h3 class="shell-sub">Черновик сессии</h3>
          <Show
            when={selectedProfileId()}
            fallback={<p class="settings-muted">Сначала выберите профиль.</p>}
          >
            <label class="field">
              <span class="field-label">Домен для сессии</span>
              <select
                data-testid="knowledge-draft-domain"
                class="field-input"
                value={draftDomainId()}
                onChange={(ev) => setDraftDomainId(ev.currentTarget.value)}
              >
                <For each={domains()}>
                  {(d) => <option value={d.id}>{d.name}</option>}
                </For>
              </select>
            </label>
            <label class="field">
              <span class="field-label">Пресет хранения для нового черновика</span>
              <select
                data-testid="knowledge-draft-retention"
                class="field-input"
                value={draftRetentionMode()}
                onChange={(ev) => setDraftRetentionMode(ev.currentTarget.value as RetentionPresetId)}
              >
                <For each={[...RETENTION_PRESET_IDS]}>
                  {(id) => <option value={id}>{retentionPresetLabel(id)}</option>}
                </For>
              </select>
            </label>
            <button data-testid="knowledge-create-draft" type="button" class="btn-primary" onClick={onCreateSessionDraft}>
              Создать черновик (draft)
            </button>
            <h4 class="shell-h4">Сессии профиля</h4>
            <ul class="session-list">
              <For each={sessions()}>
                {(s) => (
                  <li>
                    <code class="session-id">{s.id.slice(0, 8)}…</code> · {s.status} ·{" "}
                    {retentionPresetLabel(normalizeRetentionMode(s.retentionMode))} ·{" "}
                    {s.startedAt.slice(0, 19)}
                  </li>
                )}
              </For>
            </ul>
          </Show>
        </div>
      </Show>
    </section>
  );
}

function ProfileEditor(props: {
  profile: ProfileDto;
  onSave: (p: ProfileDto) => void;
  onDelete: () => void;
}) {
  const [name, setName] = createSignal(props.profile.name);
  const [resumeSummary, setResumeSummary] = createSignal(props.profile.resumeSummary);
  const [targetRole, setTargetRole] = createSignal(props.profile.targetRole);
  const [targetCompany, setTargetCompany] = createSignal(props.profile.targetCompany);
  const [primaryLanguage, setPrimaryLanguage] = createSignal<"ru" | "en">(
    props.profile.primaryLanguage === "en" ? "en" : "ru",
  );

  createEffect(() => {
    const p = props.profile;
    setName(p.name);
    setResumeSummary(p.resumeSummary);
    setTargetRole(p.targetRole);
    setTargetCompany(p.targetCompany);
    setPrimaryLanguage(p.primaryLanguage === "en" ? "en" : "ru");
  });

  return (
    <form
      class="shell-form"
      onSubmit={(e) => {
        e.preventDefault();
        props.onSave({
          ...props.profile,
          name: name(),
          resumeSummary: resumeSummary(),
          targetRole: targetRole(),
          targetCompany: targetCompany(),
          primaryLanguage: primaryLanguage(),
        });
      }}
    >
      <label class="field">
        <span class="field-label">Имя</span>
        <input data-testid="knowledge-profile-name" class="field-input" value={name()} onInput={(ev) => setName(ev.currentTarget.value)} />
      </label>
      <label class="field">
        <span class="field-label">Резюме (кратко)</span>
        <textarea
          class="field-input shell-textarea"
          rows={3}
          value={resumeSummary()}
          onInput={(ev) => setResumeSummary(ev.currentTarget.value)}
        />
      </label>
      <label class="field">
        <span class="field-label">Целевая роль</span>
        <input
          class="field-input"
          value={targetRole()}
          onInput={(ev) => setTargetRole(ev.currentTarget.value)}
        />
      </label>
      <label class="field">
        <span class="field-label">Компания</span>
        <input
          class="field-input"
          value={targetCompany()}
          onInput={(ev) => setTargetCompany(ev.currentTarget.value)}
        />
      </label>
      <label class="field">
        <span class="field-label">Язык профиля</span>
        <select
          class="field-input"
          value={primaryLanguage()}
          onChange={(ev) => setPrimaryLanguage(ev.currentTarget.value as "ru" | "en")}
        >
          <option value="ru">ru</option>
          <option value="en">en</option>
        </select>
      </label>
      <div class="shell-row">
        <button data-testid="knowledge-save-profile" type="submit" class="btn-primary">
          Сохранить профиль
        </button>
        <button data-testid="knowledge-delete-profile" type="button" class="btn-secondary" onClick={props.onDelete}>
          Удалить профиль
        </button>
      </div>
    </form>
  );
}

function StoryEditor(props: {
  story: StoryCardDto;
  onSave: (s: StoryCardDto) => void;
  onDelete: () => void;
}) {
  const [title, setTitle] = createSignal(props.story.title);
  const [situation, setSituation] = createSignal(props.story.situation);
  const [task, setTask] = createSignal(props.story.task);
  const [action, setAction] = createSignal(props.story.action);
  const [result, setResult] = createSignal(props.story.result);
  const [tags, setTags] = createSignal(props.story.tags);
  const [importance, setImportance] = createSignal(props.story.importance);

  createEffect(() => {
    const s = props.story;
    setTitle(s.title);
    setSituation(s.situation);
    setTask(s.task);
    setAction(s.action);
    setResult(s.result);
    setTags(s.tags);
    setImportance(s.importance);
  });

  return (
    <form
      class="shell-form"
      onSubmit={(e) => {
        e.preventDefault();
        props.onSave({
          ...props.story,
          title: title(),
          situation: situation(),
          task: task(),
          action: action(),
          result: result(),
          tags: tags(),
          importance: importance(),
        });
      }}
    >
      <label class="field">
        <span class="field-label">Заголовок</span>
        <input data-testid="knowledge-story-title" class="field-input" value={title()} onInput={(ev) => setTitle(ev.currentTarget.value)} />
      </label>
      <label class="field">
        <span class="field-label">Situation</span>
        <textarea
          class="field-input shell-textarea"
          rows={2}
          value={situation()}
          onInput={(ev) => setSituation(ev.currentTarget.value)}
        />
      </label>
      <label class="field">
        <span class="field-label">Task</span>
        <textarea
          class="field-input shell-textarea"
          rows={2}
          value={task()}
          onInput={(ev) => setTask(ev.currentTarget.value)}
        />
      </label>
      <label class="field">
        <span class="field-label">Action</span>
        <textarea
          class="field-input shell-textarea"
          rows={2}
          value={action()}
          onInput={(ev) => setAction(ev.currentTarget.value)}
        />
      </label>
      <label class="field">
        <span class="field-label">Result</span>
        <textarea
          class="field-input shell-textarea"
          rows={2}
          value={result()}
          onInput={(ev) => setResult(ev.currentTarget.value)}
        />
      </label>
      <label class="field">
        <span class="field-label">Теги</span>
        <input class="field-input" value={tags()} onInput={(ev) => setTags(ev.currentTarget.value)} />
      </label>
      <label class="field">
        <span class="field-label">Важность</span>
        <input
          class="field-input"
          type="number"
          value={importance()}
          onInput={(ev) => setImportance(Number(ev.currentTarget.value))}
        />
      </label>
      <div class="shell-row">
        <button data-testid="knowledge-save-story" type="submit" class="btn-primary">
          Сохранить карточку
        </button>
        <button data-testid="knowledge-delete-story" type="button" class="btn-secondary" onClick={props.onDelete}>
          Удалить
        </button>
      </div>
    </form>
  );
}

function SheetEditor(props: {
  sheet: CheatsheetDto;
  onSave: (s: CheatsheetDto) => void;
  onDelete: () => void;
}) {
  const [title, setTitle] = createSignal(props.sheet.title);
  const [markdownPath, setMarkdownPath] = createSignal(props.sheet.markdownPath);

  createEffect(() => {
    const s = props.sheet;
    setTitle(s.title);
    setMarkdownPath(s.markdownPath);
  });

  return (
    <form
      class="shell-form"
      onSubmit={(e) => {
        e.preventDefault();
        props.onSave({
          ...props.sheet,
          title: title(),
          markdownPath: markdownPath(),
        });
      }}
    >
      <label class="field">
        <span class="field-label">Название</span>
        <input data-testid="knowledge-sheet-title" class="field-input" value={title()} onInput={(ev) => setTitle(ev.currentTarget.value)} />
      </label>
      <label class="field">
        <span class="field-label">Путь к markdown</span>
        <input
          class="field-input"
          value={markdownPath()}
          onInput={(ev) => setMarkdownPath(ev.currentTarget.value)}
        />
      </label>
      <div class="shell-row">
        <button data-testid="knowledge-save-sheet" type="submit" class="btn-primary">
          Сохранить
        </button>
        <button data-testid="knowledge-delete-sheet" type="button" class="btn-secondary" onClick={props.onDelete}>
          Удалить
        </button>
      </div>
    </form>
  );
}
