import { createMemo, createSignal, For, onMount, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type { ProfileDto, ReviewBundleDto, SessionDto } from "./contracts";
import { errorMessage } from "./contracts";

function downloadMarkdownFile(filename: string, body: string) {
  const blob = new Blob([body], { type: "text/markdown;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.rel = "noopener";
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

export default function ReviewShell() {
  const [error, setError] = createSignal<string | null>(null);
  const [banner, setBanner] = createSignal<string | null>(null);
  const [loadingList, setLoadingList] = createSignal(true);
  const [loadingBundle, setLoadingBundle] = createSignal(false);
  const [exporting, setExporting] = createSignal(false);
  const [savingNotes, setSavingNotes] = createSignal(false);

  const [profiles, setProfiles] = createSignal<ProfileDto[]>([]);
  const [selectedProfileId, setSelectedProfileId] = createSignal<string | null>(null);
  const [sessions, setSessions] = createSignal<SessionDto[]>([]);
  const [sessionId, setSessionId] = createSignal<string>("");

  const [bundle, setBundle] = createSignal<ReviewBundleDto | null>(null);
  const [notesDraft, setNotesDraft] = createSignal("");
  const [tagsDraft, setTagsDraft] = createSignal("");

  const questionChunkIds = createMemo(() => {
    const b = bundle();
    if (!b) {
      return new Set<string>();
    }
    return new Set(b.questions.map((q) => q.transcriptChunkId));
  });

  async function loadProfiles() {
    const list = await invoke<ProfileDto[]>("list_profiles");
    setProfiles(list);
    if (list.length === 0) {
      setSelectedProfileId(null);
      setSessions([]);
      setSessionId("");
      return;
    }
    const pid = selectedProfileId() ?? list[0].id;
    setSelectedProfileId(pid);
    await loadSessions(pid);
  }

  async function loadSessions(profileId: string) {
    const list = await invoke<SessionDto[]>("list_sessions_for_profile", { profileId });
    setSessions(list);
    const pick = list[0];
    if (pick) {
      setSessionId(pick.id);
    } else {
      setSessionId("");
      setBundle(null);
    }
  }

  async function loadBundleForCurrentSession() {
    const sid = sessionId().trim();
    if (!sid) {
      setBundle(null);
      return;
    }
    setLoadingBundle(true);
    setError(null);
    try {
      const b = await invoke<ReviewBundleDto>("review_bundle_for_session", { sessionId: sid });
      setBundle(b);
      setNotesDraft(b.session.notes);
      setTagsDraft(b.session.tags);
    } catch (e) {
      setBundle(null);
      setError(errorMessage(e));
    } finally {
      setLoadingBundle(false);
    }
  }

  async function onExportMarkdown() {
    const sid = sessionId().trim();
    if (!sid) {
      return;
    }
    setExporting(true);
    setError(null);
    setBanner(null);
    try {
      const md = await invoke<string>("review_export_markdown", { sessionId: sid });
      const short = sid.slice(0, 8);
      downloadMarkdownFile(`interviewforge-session-${short}.md`, md);
      setBanner("Файл Markdown сохранён через загрузку браузера (локально, без облака).");
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setExporting(false);
    }
  }

  async function onSaveNotes() {
    const sid = sessionId().trim();
    if (!sid) {
      return;
    }
    setSavingNotes(true);
    setError(null);
    setBanner(null);
    try {
      await invoke("update_session_notes", {
        sessionId: sid,
        notes: notesDraft(),
        tags: tagsDraft(),
      });
      setBanner("Заметки и теги сохранены в SQLite.");
      await loadBundleForCurrentSession();
      if (selectedProfileId()) {
        await loadSessions(selectedProfileId()!);
      }
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setSavingNotes(false);
    }
  }

  onMount(async () => {
    setLoadingList(true);
    setError(null);
    try {
      await loadProfiles();
      await loadBundleForCurrentSession();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setLoadingList(false);
    }
  });

  return (
    <section class="shell shell-review">
      <h2 class="shell-heading">Разбор сессии</h2>
      <p class="shell-lead">
        Данные только из локальной SQLite: транскрипт, зафиксированные вопросы, сохранённые подсказки и события
        стоимости. Экспорт — один файл Markdown на диск через загрузку (без облака и PDF).
      </p>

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

      <Show when={loadingList()}>
        <p class="settings-muted">Загрузка профилей…</p>
      </Show>

      <Show when={!loadingList() && profiles().length === 0}>
        <p class="settings-muted">Нет профилей — создайте профиль в «База знаний».</p>
      </Show>

      <Show when={profiles().length > 0}>
        <div class="review-toolbar">
          <label class="field review-field-inline">
            <span class="field-label">Профиль</span>
            <select
              data-testid="review-profile-select"
              class="field-input"
              value={selectedProfileId() ?? ""}
              onChange={async (ev) => {
                const v = ev.currentTarget.value || null;
                setSelectedProfileId(v);
                setBundle(null);
                if (v) {
                  await loadSessions(v);
                  await loadBundleForCurrentSession();
                }
              }}
            >
              <For each={profiles()}>
                {(p) => <option value={p.id}>{p.name}</option>}
              </For>
            </select>
          </label>
          <label class="field review-field-inline review-field-grow">
            <span class="field-label">Сессия</span>
            <select
              data-testid="review-session-select"
              class="field-input"
              value={sessionId()}
              onChange={async (ev) => {
                setSessionId(ev.currentTarget.value);
                await loadBundleForCurrentSession();
              }}
            >
              <For each={sessions()}>
                {(s) => (
                  <option value={s.id}>
                    {s.id.slice(0, 8)}… · {s.status} · {s.startedAt.slice(0, 19)}
                  </option>
                )}
              </For>
            </select>
          </label>
          <button
            data-testid="review-export-markdown"
            type="button"
            class="btn-primary"
            disabled={!sessionId().trim() || exporting()}
            onClick={() => void onExportMarkdown()}
          >
            {exporting() ? "Экспорт…" : "Скачать Markdown"}
          </button>
        </div>
        <Show when={sessions().length === 0}>
          <p class="settings-muted">У этого профиля пока нет сессий.</p>
        </Show>
      </Show>

      <Show when={loadingBundle()}>
        <p class="settings-muted">Загрузка данных сессии…</p>
      </Show>

      <Show when={bundle()}>
        {(b) => (
          <div class="review-detail">
            <section class="review-section" aria-label="Сводка">
              <h3 class="shell-sub">Сводка</h3>
              <ul class="review-summary-list">
                <li>
                  <strong>Профиль:</strong> {b().profileName}
                </li>
                <li>
                  <strong>Домен:</strong> {b().domainName}
                </li>
                <li>
                  <strong>Статус сессии:</strong> {b().session.status}
                </li>
                <li>
                  <strong>Начало:</strong> {b().session.startedAt}
                </li>
                <li>
                  <strong>Сумма cost_event (оценка):</strong> $
                  {b().costTotalUsd.toFixed(4)} USD
                </li>
                <li>
                  <strong>Строк транскрипта:</strong> {b().transcript.length} ·{" "}
                  <strong>вопросов:</strong> {b().questions.length} · <strong>событий стоимости:</strong>{" "}
                  {b().costEvents.length}
                </li>
              </ul>
            </section>

            <section class="review-section" aria-label="Заметки и теги">
              <h3 class="shell-sub">Заметки и теги</h3>
              <p class="settings-muted">Сохраняются в строке сессии в SQLite (без секретов).</p>
              <label class="field">
                <span class="field-label">Заметки</span>
                <textarea
                  data-testid="review-notes-input"
                  class="field-input shell-textarea"
                  rows={3}
                  value={notesDraft()}
                  onInput={(ev) => setNotesDraft(ev.currentTarget.value)}
                />
              </label>
              <label class="field">
                <span class="field-label">Теги</span>
                <input
                  data-testid="review-tags-input"
                  class="field-input"
                  type="text"
                  value={tagsDraft()}
                  onInput={(ev) => setTagsDraft(ev.currentTarget.value)}
                  placeholder="например: onsite, round-2"
                />
              </label>
              <button
                data-testid="review-save-notes"
                type="button"
                class="shell-btn-add"
                disabled={savingNotes()}
                onClick={() => void onSaveNotes()}
              >
                {savingNotes() ? "Сохранение…" : "Сохранить заметки"}
              </button>
            </section>

            <section class="review-section" aria-label="Транскрипт">
              <h3 class="shell-sub">Транскрипт</h3>
              <Show
                when={b().transcript.length > 0}
                fallback={<p class="settings-muted">Пусто.</p>}
              >
                <ul class="review-transcript-list">
                  <For each={b().transcript}>
                    {(line) => (
                      <li
                        class={`review-transcript-item ${line.isPartial ? "is-partial" : ""} ${
                          questionChunkIds().has(line.id) ? "has-question" : ""
                        }`}
                      >
                        <div class="review-transcript-meta">
                          <span class="review-transcript-speaker">{line.speaker}</span>
                          <span class="review-transcript-time">
                            {line.startSec.toFixed(1)}s–{line.endSec.toFixed(1)}s
                          </span>
                          {line.isPartial ? <span class="review-badge">partial</span> : null}
                          {questionChunkIds().has(line.id) ? (
                            <span class="review-badge review-badge-q">вопрос</span>
                          ) : null}
                        </div>
                        <pre class="review-transcript-text">{line.text}</pre>
                      </li>
                    )}
                  </For>
                </ul>
              </Show>
            </section>

            <section class="review-section" aria-label="Вопросы и подсказки">
              <h3 class="shell-sub">Вопросы и подсказки</h3>
              <Show when={b().questions.length === 0}>
                <p class="settings-muted">Нет зафиксированных вопросов для этой сессии.</p>
              </Show>
              <For each={b().questions}>
                {(q, i) => (
                  <article class="review-question-card">
                    <header class="review-question-head">
                      <span class="review-question-title">Вопрос {i() + 1}</span>
                      <span class="review-badge">{q.questionType}</span>
                      <span class="review-badge">этап {q.detectionStage}</span>
                      <span class="settings-muted">увер. {q.confidence.toFixed(2)}</span>
                    </header>
                    <p class="review-question-body">{q.normalizedText}</p>
                    <Show
                      when={q.responses.length > 0}
                      fallback={<p class="settings-muted">Нет сохранённых ответов ассистента.</p>}
                    >
                      <For each={q.responses}>
                        {(r, j) => (
                          <div class="review-response-block">
                            <div class="review-response-meta">
                              Ответ {j() + 1}: {r.provider} · {r.model}
                              {r.isDeepThink ? " · Deep Think" : ""} · ~${r.estimatedCostUsd.toFixed(4)}
                            </div>
                            <div class="review-hint-block">
                              <span class="hint-section-label">[ANSWER]</span>
                              <pre class="hint-pre">{r.answerText}</pre>
                            </div>
                            <div class="review-hint-block">
                              <span class="hint-section-label">[ADVICE]</span>
                              <p class="hint-advice">{r.adviceText}</p>
                            </div>
                          </div>
                        )}
                      </For>
                    </Show>
                  </article>
                )}
              </For>
            </section>

            <section class="review-section" aria-label="Стоимость">
              <h3 class="shell-sub">События стоимости</h3>
              <Show
                when={b().costEvents.length > 0}
                fallback={<p class="settings-muted">Нет записей cost_event.</p>}
              >
                <div class="review-table-wrap">
                  <table class="review-cost-table" data-testid="review-cost-table">
                    <thead>
                      <tr>
                        <th>Время</th>
                        <th>Тип</th>
                        <th>Модель</th>
                        <th>USD</th>
                      </tr>
                    </thead>
                    <tbody>
                      <For each={b().costEvents}>
                        {(e) => (
                          <tr>
                            <td>{e.createdAt.slice(0, 19)}</td>
                            <td>{e.eventType}</td>
                            <td>
                              {e.provider} · {e.model}
                            </td>
                            <td>{e.amountUsd.toFixed(4)}</td>
                          </tr>
                        )}
                      </For>
                    </tbody>
                  </table>
                </div>
              </Show>
            </section>
          </div>
        )}
      </Show>
    </section>
  );
}
