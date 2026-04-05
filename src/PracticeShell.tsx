import { Channel, invoke } from "@tauri-apps/api/core";
import { createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { keyboardEventTargetIsEditable } from "./sessionControlsStorage";
import type {
  CostStreamEvent,
  DomainProfileDto,
  HintStreamEvent,
  ProfileDto,
  SessionDto,
  StatusStreamEvent,
  TranscriptStreamEvent,
} from "./contracts";
import { errorMessage } from "./contracts";
import HintPanel from "./components/HintPanel";
import {
  applyCostEvent,
  applyHintEvent,
  applyStatusEvent,
  formatHintFailureDetail,
  initialCostState,
  initialHintBuffers,
  initialStatusState,
  type CostUiState,
  type HintBuffers,
  type StatusUiState,
} from "./liveStreamApply";
import {
  HINT_OUTPUT_CONTRACT_SAMPLE,
  parseHintOutput,
  type ParsedHintOutput,
} from "./hintOutputParse";

type HintUiPhase = "idle" | "running" | "ready" | "failed";

export default function PracticeShell() {
  const [error, setError] = createSignal<string | null>(null);
  const [streamsReady, setStreamsReady] = createSignal(false);
  const [busy, setBusy] = createSignal(false);

  const [profiles, setProfiles] = createSignal<ProfileDto[]>([]);
  const [domains, setDomains] = createSignal<DomainProfileDto[]>([]);
  const [sessions, setSessions] = createSignal<SessionDto[]>([]);
  const [selectedProfileId, setSelectedProfileId] = createSignal<string | null>(null);
  const [selectedDomainId, setSelectedDomainId] = createSignal<string | null>(null);
  const [sessionId, setSessionId] = createSignal<string>("");

  const [question, setQuestion] = createSignal("");
  const [preparedText, setPreparedText] = createSignal<string | null>(null);
  const [detectedQuestionId, setDetectedQuestionId] = createSignal<string | null>(null);

  const [hint, setHint] = createSignal<HintBuffers>(initialHintBuffers());
  const [cost, setCost] = createSignal<CostUiState>(initialCostState());
  const [status, setStatus] = createSignal<StatusUiState>(initialStatusState());
  const [hintBusy, setHintBusy] = createSignal(false);
  const [hintUiPhase, setHintUiPhase] = createSignal<HintUiPhase>("idle");
  const [hintErrorDetail, setHintErrorDetail] = createSignal<string | null>(null);

  const [promptNames, setPromptNames] = createSignal<string[]>([]);
  const [selectedPrompt, setSelectedPrompt] = createSignal("");
  const [promptBody, setPromptBody] = createSignal<string | null>(null);
  const [promptError, setPromptError] = createSignal<string | null>(null);
  const [promptLoading, setPromptLoading] = createSignal(false);

  const [rawModelOutput, setRawModelOutput] = createSignal("");
  const [parsed, setParsed] = createSignal<ParsedHintOutput | null>(null);

  let chT: Channel<TranscriptStreamEvent> | undefined;
  let chH: Channel<HintStreamEvent> | undefined;
  let chC: Channel<CostStreamEvent> | undefined;
  let chS: Channel<StatusStreamEvent> | undefined;

  async function loadSessionsForProfile(profileId: string) {
    const list = await invoke<SessionDto[]>("list_sessions_for_profile", { profileId });
    setSessions(list);
    const draft = list.find((s) => s.status === "draft");
    const pick = draft ?? list[0];
    if (pick) {
      setSessionId(pick.id);
    } else {
      setSessionId("");
    }
  }

  async function loadBasics() {
    try {
      const [plist, dlist] = await Promise.all([
        invoke<ProfileDto[]>("list_profiles"),
        invoke<DomainProfileDto[]>("list_domain_profiles"),
      ]);
      setProfiles(plist);
      setDomains(dlist);
      if (dlist.length > 0 && !selectedDomainId()) {
        setSelectedDomainId(dlist[0].id);
      }
      if (plist.length === 0) {
        setSelectedProfileId(null);
        setSessions([]);
        setSessionId("");
        return;
      }
      const pid = selectedProfileId() ?? plist[0].id;
      setSelectedProfileId(pid);
      await loadSessionsForProfile(pid);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function registerChannels() {
    chT = new Channel<TranscriptStreamEvent>(() => {
      /* Practice does not render live transcript; ignore STT events. */
    });
    chH = new Channel<HintStreamEvent>((msg) => {
      setHint((prev) => applyHintEvent(prev, msg));
      if (msg.kind === "hintRunStarted") {
        setHintUiPhase("running");
        setHintErrorDetail(null);
      }
      if (msg.kind === "hintComplete") {
        setHintUiPhase("ready");
      }
      if (msg.kind === "hintFailed") {
        setHintUiPhase("failed");
        setHintErrorDetail(formatHintFailureDetail(msg.code));
      }
    });
    chC = new Channel<CostStreamEvent>((msg) => {
      setCost((prev) => applyCostEvent(prev, msg));
    });
    chS = new Channel<StatusStreamEvent>((msg) => {
      setStatus((prev) => applyStatusEvent(prev, msg));
    });
    await invoke("register_stream_channels", {
      dto: {
        transcript: chT,
        hint: chH,
        cost: chC,
        status: chS,
      },
    });
    setStreamsReady(true);
  }

  async function wireStreams() {
    setError(null);
    setBusy(true);
    try {
      await registerChannels();
    } catch (e) {
      setError(errorMessage(e));
      setStreamsReady(false);
    } finally {
      setBusy(false);
    }
  }

  onMount(() => {
    void wireStreams();
    void loadBasics();
    void (async () => {
      try {
        const list = await invoke<string[]>("list_prompt_files");
        setPromptNames(list);
        const hint = list.find((n) => n === "hint.md");
        const first = hint ?? list[0];
        if (first) {
          setSelectedPrompt(first);
          await loadPrompt(first);
        }
      } catch (e) {
        setPromptError(errorMessage(e));
      }
    })();

    const onKey = (ev: KeyboardEvent) => {
      if (keyboardEventTargetIsEditable(ev)) {
        return;
      }
      if (ev.key === "Escape") {
        ev.preventDefault();
        void practiceEmergencyStop();
        return;
      }
      if (!ev.ctrlKey || !ev.shiftKey || ev.repeat) {
        return;
      }
      const key = ev.key.length === 1 ? ev.key.toLowerCase() : ev.key;
      if (key === "d") {
        ev.preventDefault();
        if (streamsReady() && sessionId().trim() && question().trim() && !hintBusy()) {
          void runLlmHint(true);
        }
        return;
      }
      if (key === "r") {
        ev.preventDefault();
        const regenOk =
          streamsReady() &&
          sessionId().trim() &&
          question().trim() &&
          questionsAligned() &&
          !hintBusy() &&
          (hintUiPhase() === "ready" || hintUiPhase() === "failed");
        if (regenOk) {
          void runLlmHint(false);
        }
      }
    };
    window.addEventListener("keydown", onKey);
    onCleanup(() => window.removeEventListener("keydown", onKey));
  });

  onCleanup(() => {
    void invoke("clear_stream_channels").catch(() => {});
  });

  async function loadPrompt(name: string) {
    if (!name) {
      setPromptBody(null);
      return;
    }
    setPromptLoading(true);
    setPromptError(null);
    try {
      const text = await invoke<string>("read_prompt_file", { name });
      setPromptBody(text);
    } catch (e) {
      setPromptBody(null);
      setPromptError(errorMessage(e));
    } finally {
      setPromptLoading(false);
    }
  }

  async function onCreateDraft() {
    const pid = selectedProfileId();
    const did = selectedDomainId();
    if (!pid || !did) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const id = await invoke<string>("create_session_draft", {
        dto: {
          profileId: pid,
          domainProfileId: did,
        },
      });
      await loadSessionsForProfile(pid);
      setSessionId(id);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function registerQuestionOnly() {
    const sid = sessionId().trim();
    const q = question().trim();
    if (!streamsReady() || !sid || !q) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const dq = await invoke<string>("practice_register_typed_question", {
        params: {
          sessionId: sid,
          questionText: q,
        },
      });
      setPreparedText(q);
      setDetectedQuestionId(dq);
      setHint(initialHintBuffers());
      setHintUiPhase("idle");
      setHintErrorDetail(null);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  function questionsAligned() {
    const p = preparedText();
    const q = question().trim();
    return Boolean(p !== null && p === q && detectedQuestionId());
  }

  async function ensureDetectedQuestionId(): Promise<string | null> {
    const sid = sessionId().trim();
    const q = question().trim();
    if (!sid || !q) {
      return null;
    }
    if (questionsAligned()) {
      return detectedQuestionId();
    }
    const dq = await invoke<string>("practice_register_typed_question", {
      params: {
        sessionId: sid,
        questionText: q,
      },
    });
    setPreparedText(q);
    setDetectedQuestionId(dq);
    return dq;
  }

  async function runLlmHint(deepThink: boolean) {
    const sid = sessionId().trim();
    if (!streamsReady() || !sid || !question().trim()) {
      return;
    }
    setHintBusy(true);
    setHintUiPhase("running");
    setHintErrorDetail(null);
    setError(null);
    try {
      const dq = await ensureDetectedQuestionId();
      if (!dq) {
        setHintUiPhase("idle");
        return;
      }
      await invoke("llm_run_hint", {
        params: {
          sessionId: sid,
          detectedQuestionId: dq,
          deepThink,
        },
      });
    } catch (e) {
      setHintUiPhase("failed");
      setHintErrorDetail(errorMessage(e));
      setError(errorMessage(e));
    } finally {
      setHintBusy(false);
    }
  }

  async function practiceEmergencyStop() {
    setBusy(true);
    setError(null);
    try {
      await invoke("clear_stream_channels");
      setStreamsReady(false);
      chT = undefined;
      chH = undefined;
      chC = undefined;
      chS = undefined;
      setHint(initialHintBuffers());
      setHintUiPhase("idle");
      setHintErrorDetail(null);
      setHintBusy(false);
      await registerChannels();
      setStreamsReady(true);
    } catch (e) {
      setError(errorMessage(e));
      setStreamsReady(false);
    } finally {
      setBusy(false);
    }
  }

  const providerMini = () => {
    const s = status();
    if (s.provider && s.model) {
      return `${s.provider} · ${s.model}`;
    }
    return null;
  };

  const costLine = () => {
    const t = cost().totalUsd;
    if (t === null || Number.isNaN(t)) {
      return "Оценка стоимости сессии: —";
    }
    return `Оценка стоимости сессии: $${t.toFixed(4)} ${cost().currency}`;
  };

  const canRequestHint = () =>
    streamsReady() && sessionId().trim().length > 0 && question().trim().length > 0;

  const canRegenerate = () =>
    canRequestHint() &&
    questionsAligned() &&
    !hintBusy() &&
    (hintUiPhase() === "ready" || hintUiPhase() === "failed");

  function onInsertSample() {
    setRawModelOutput(HINT_OUTPUT_CONTRACT_SAMPLE);
    setParsed(null);
  }

  function onParse() {
    setParsed(parseHintOutput(rawModelOutput()));
  }

  return (
    <section class="shell shell-practice">
      <h2 class="shell-heading">Практика</h2>
      <p class="shell-lead">
        Тренировка без микрофона: вопрос вводите вручную, подсказки — как в Live (<code>hint.md</code>, домен, контекст из
        базы). Нужны профиль и сессия (черновик — в «База знаний»). Доступны fast, перегенерация и Deep Think.
      </p>
      <p class="practice-hotkey-hint">
        Горячие клавиши (окно в фокусе, не в поле ввода): <kbd>Esc</kbd> — сброс IPC и подсказки; <kbd>Ctrl+Shift+D</kbd>{" "}
        — Deep Think; <kbd>Ctrl+Shift+R</kbd> — перегенерация (когда доступна).
      </p>

      <Show when={error()}>
        <p class="banner banner-err" role="alert">
          {error()}
        </p>
      </Show>

      <div class="practice-block">
        <h3 class="shell-sub">Контекст (профиль · домен · сессия)</h3>
        <p class="settings-muted">
          Домен сессии задаёт файл вроде <code>behavioral.md</code> вместе с <code>hint.md</code>. Черновик подходит для
          практики без запуска live STT.
        </p>
        <Show
          when={profiles().length > 0}
          fallback={
            <p class="empty-state-hint" data-testid="practice-empty-no-profiles">
              Нет профилей. Создайте профиль в разделе <strong>«База знаний»</strong>, затем черновик сессии.
            </p>
          }
        >
          <div class="practice-row">
            <label class="field practice-field-inline">
              <span class="field-label">Профиль</span>
              <select
                data-testid="practice-profile-select"
                class="field-input"
                value={selectedProfileId() ?? ""}
                onChange={(ev) => {
                  const v = ev.currentTarget.value || null;
                  setSelectedProfileId(v);
                  setPreparedText(null);
                  setDetectedQuestionId(null);
                  setHint(initialHintBuffers());
                  setHintUiPhase("idle");
                  if (v) {
                    void loadSessionsForProfile(v).catch((err) => setError(errorMessage(err)));
                  }
                }}
              >
                <For each={profiles()}>
                  {(p) => <option value={p.id}>{p.name}</option>}
                </For>
              </select>
            </label>
            <label class="field practice-field-inline">
              <span class="field-label">Домен (новый черновик)</span>
              <select
                data-testid="practice-domain-select"
                class="field-input"
                value={selectedDomainId() ?? ""}
                onChange={(ev) => setSelectedDomainId(ev.currentTarget.value || null)}
              >
                <For each={domains()}>
                  {(d) => (
                    <option value={d.id}>
                      {d.name}
                      {d.isBuiltin ? "" : " *"}
                    </option>
                  )}
                </For>
              </select>
            </label>
          </div>
          <div class="practice-row">
            <label class="field practice-field-inline practice-field-grow">
              <span class="field-label">Сессия</span>
              <Show
                when={sessions().length > 0}
                fallback={
                  <span class="settings-muted">
                    Нет сессий — в «База знаний» создайте черновик для этого профиля.
                  </span>
                }
              >
                <select
                  data-testid="practice-session-select"
                  class="field-input"
                  value={sessionId()}
                  onChange={(ev) => {
                    setSessionId(ev.currentTarget.value);
                    setPreparedText(null);
                    setDetectedQuestionId(null);
                    setHint(initialHintBuffers());
                    setHintUiPhase("idle");
                  }}
                >
                  <For each={sessions()}>
                    {(s) => (
                      <option value={s.id}>
                        {s.id.slice(0, 8)}… · {s.status}
                      </option>
                    )}
                  </For>
                </select>
              </Show>
            </label>
            <button
              data-testid="practice-create-draft"
              type="button"
              class="shell-btn-add"
              disabled={!selectedProfileId() || !selectedDomainId() || busy()}
              onClick={() => void onCreateDraft()}
            >
              Новый черновик
            </button>
          </div>
        </Show>
      </div>

      <div class="practice-block">
        <h3 class="shell-sub">Вопрос</h3>
        <label class="field">
          <span class="field-label">Текст вопроса (как у интервьюера)</span>
          <textarea
            data-testid="practice-question-input"
            class="field-input shell-textarea"
            rows={4}
            value={question()}
            onInput={(ev) => setQuestion(ev.currentTarget.value)}
            placeholder="Например: Расскажите о случае, когда вы не успели в срок."
          />
        </label>
        <div class="practice-row">
          <button
            data-testid="practice-register-question"
            type="button"
            class="shell-btn-add"
            disabled={!canRequestHint() || busy() || hintBusy()}
            onClick={() => void registerQuestionOnly()}
          >
            Зафиксировать вопрос
          </button>
          <span class="settings-muted">
            {questionsAligned()
              ? "Вопрос зафиксирован для перегенерации и Deep Think."
              : "Перед перегенерацией зафиксируйте вопрос или запустите fast — вопрос будет записан в сессию."}
          </span>
        </div>
      </div>

      <Show when={busy() && !streamsReady()}>
        <p class="settings-muted" role="status">
          Подключение каналов…
        </p>
      </Show>

      <HintPanel
        surface="practice"
        typeLabel={null}
        answer={hint().answer}
        advice={hint().advice}
        providerLabel={providerMini()}
        hintPhase={hintUiPhase()}
        hintError={hintErrorDetail()}
        canRequestHint={canRequestHint()}
        canRegenerate={canRegenerate()}
        hintBusy={hintBusy()}
        onFastHint={() => void runLlmHint(false)}
        onRegenerate={() => void runLlmHint(false)}
        onDeepThink={() => void runLlmHint(true)}
      />

      <div class="practice-row practice-emergency-row">
        <button
          data-testid="practice-emergency-stop"
          type="button"
          class="btn-danger"
          disabled={busy()}
          onClick={() => void practiceEmergencyStop()}
          title="Сбрасывает IPC-каналы подсказки и переподключает их (прерывает зависший поток в UI). Esc."
        >
          Аварийная остановка (сброс каналов)
        </button>
      </div>

      <footer class="practice-llm-footer" aria-label="Статус LiteLLM и стоимость">
        <div class="practice-llm-footer-row">
          <span class={`status-dot ${status().phase === "thinking" ? "status-dot-think" : "status-dot-listen"}`} />
          <span class="settings-muted">
            Фаза: {status().phase}
            {status().detail ? ` · ${status().detail}` : ""}
          </span>
        </div>
        <p class="settings-muted practice-cost-line">{costLine()}</p>
      </footer>

      <div class="practice-block">
        <h3 class="shell-sub">Файлы промптов (просмотр)</h3>
        <Show when={promptError()}>
          <p class="banner banner-err" role="alert">
            {promptError()}
          </p>
        </Show>
        <div class="practice-row">
          <label class="field practice-field-inline">
            <span class="field-label">Файл</span>
            <select
              class="field-input"
              value={selectedPrompt()}
              disabled={promptNames().length === 0}
              onChange={async (ev) => {
                const v = ev.currentTarget.value;
                setSelectedPrompt(v);
                await loadPrompt(v);
              }}
            >
              <For each={promptNames()}>
                {(n) => <option value={n}>{n}</option>}
              </For>
            </select>
          </label>
          <Show when={promptLoading()}>
            <span class="settings-muted">Загрузка…</span>
          </Show>
        </div>
        <Show when={promptBody() !== null}>
          <pre class="practice-prompt-preview">{promptBody() ?? ""}</pre>
        </Show>
      </div>

      <div class="practice-block">
        <h3 class="shell-sub">Проверка парсера вывода</h3>
        <p class="settings-muted">
          Локальная проверка контракта [TYPE] / [ANSWER] / [ADVICE] на произвольном тексте (без вызова модели).
        </p>
        <div class="practice-row">
          <button data-testid="practice-insert-sample" type="button" class="shell-btn-add" onClick={onInsertSample}>
            Подставить пример контракта
          </button>
          <button data-testid="practice-parse-output" type="button" class="btn-primary" onClick={onParse}>
            Разобрать
          </button>
        </div>
        <label class="field">
          <span class="field-label">Сырой вывод модели</span>
          <textarea
            data-testid="practice-raw-output"
            class="field-input shell-textarea practice-raw"
            rows={8}
            value={rawModelOutput()}
            onInput={(ev) => setRawModelOutput(ev.currentTarget.value)}
          />
        </label>

        <Show when={parsed()}>
          {(p) => (
            <div class="practice-parse-result" role="region" aria-label="Результат разбора">
              <Show when={p().issues.length > 0}>
                <div class="parse-issues">
                  <span class="field-label">Замечания</span>
                  <ul class="parse-issue-list">
                    <For each={p().issues}>
                      {(it) => (
                        <li>
                          <code>{it.code}</code> — {it.message}
                        </li>
                      )}
                    </For>
                  </ul>
                </div>
              </Show>
              <div class="hint-section">
                <h4 class="hint-section-label">[TYPE]</h4>
                <p class="parse-value">{p().typeLabel ?? "—"}</p>
              </div>
              <div class="hint-section">
                <h4 class="hint-section-label">[ANSWER]</h4>
                <Show when={p().answer.trim().length > 0} fallback={<p class="live-placeholder">—</p>}>
                  <pre class="hint-pre">{p().answer}</pre>
                </Show>
              </div>
              <div class="hint-section">
                <h4 class="hint-section-label">[ADVICE]</h4>
                <Show when={p().advice.trim().length > 0} fallback={<p class="live-placeholder">—</p>}>
                  <p class="hint-advice">{p().advice}</p>
                </Show>
              </div>
            </div>
          )}
        </Show>
      </div>
    </section>
  );
}
