import { Channel, invoke } from "@tauri-apps/api/core";
import { createSignal, For, onCleanup, onMount, Show } from "solid-js";
import type {
  CostStreamEvent,
  HintStreamEvent,
  ProfileDto,
  SessionDto,
  StatusStreamEvent,
  TranscriptStreamEvent,
} from "./contracts";
import { DEEPGRAM_SESSION_IDLE_DETAIL, errorMessage, MOCK_ENGINE_IDLE_DETAIL } from "./contracts";
import HintPanel from "./components/HintPanel";
import LiveControlBar from "./components/LiveControlBar";
import TranscriptPanel from "./components/TranscriptPanel";
import {
  applyCostEvent,
  applyHintEvent,
  applyStatusEvent,
  applyTranscriptEvent,
  formatHintFailureDetail,
  initialCostState,
  initialHintBuffers,
  initialStatusState,
  type CostUiState,
  type HintBuffers,
  type StatusUiState,
  type TranscriptLine,
} from "./liveStreamApply";
import { loadAutoHintPreference, saveAutoHintPreference } from "./liveHintStorage";
import {
  keyboardEventTargetIsEditable,
  loadLastSttEngine,
  saveLastSttEngine,
  type LastSttEngine,
} from "./sessionControlsStorage";

type SessionUi = "idle" | "live" | "paused";

/** Hint orchestration: idle → running (LLM) → ready | failed */
type HintUiPhase = "idle" | "running" | "ready" | "failed";

export default function LiveShell() {
  const [error, setError] = createSignal<string | null>(null);
  const [streamsReady, setStreamsReady] = createSignal(false);
  const [busy, setBusy] = createSignal(false);
  const [sessionUi, setSessionUi] = createSignal<SessionUi>("idle");
  const [mockRunning, setMockRunning] = createSignal(false);
  const [deepgramRunning, setDeepgramRunning] = createSignal(false);
  /** Windows WASAPI loopback → same channel as manual `deepgram_stt_push_pcm`. */
  const [useWasapiLoopback, setUseWasapiLoopback] = createSignal(true);

  const [profiles, setProfiles] = createSignal<ProfileDto[]>([]);
  const [selectedProfileId, setSelectedProfileId] = createSignal<string | null>(null);
  const [sessions, setSessions] = createSignal<SessionDto[]>([]);
  const [sessionId, setSessionId] = createSignal<string>("");

  const [lines, setLines] = createSignal<TranscriptLine[]>([]);
  const [hint, setHint] = createSignal<HintBuffers>(initialHintBuffers());
  const [cost, setCost] = createSignal<CostUiState>(initialCostState());
  const [status, setStatus] = createSignal<StatusUiState>(initialStatusState());
  const [lastDetectedQuestion, setLastDetectedQuestion] = createSignal<{
    detectedQuestionId: string;
    sessionId: string;
  } | null>(null);
  const [hintBusy, setHintBusy] = createSignal(false);
  const [hintUiPhase, setHintUiPhase] = createSignal<HintUiPhase>("idle");
  const [hintErrorDetail, setHintErrorDetail] = createSignal<string | null>(null);
  const [autoHintAfterQuestion, setAutoHintAfterQuestion] = createSignal(loadAutoHintPreference());
  const [lastSttEngine, setLastSttEngine] = createSignal<LastSttEngine | null>(loadLastSttEngine());

  let chT: Channel<TranscriptStreamEvent> | undefined;
  let chH: Channel<HintStreamEvent> | undefined;
  let chC: Channel<CostStreamEvent> | undefined;
  let chS: Channel<StatusStreamEvent> | undefined;

  function resetLiveBuffers() {
    setLines([]);
    setHint(initialHintBuffers());
    setCost(initialCostState());
    setStatus(initialStatusState());
    setLastDetectedQuestion(null);
    setHintUiPhase("idle");
    setHintErrorDetail(null);
  }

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

  async function loadProfilesAndSessions() {
    try {
      const plist = await invoke<ProfileDto[]>("list_profiles");
      setProfiles(plist);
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
    chT = new Channel<TranscriptStreamEvent>((msg) => {
      setLines((prev) => applyTranscriptEvent(prev, msg));
      if (msg.kind === "questionDetected") {
        setHint(initialHintBuffers());
        setHintUiPhase("idle");
        setHintErrorDetail(null);
        setLastDetectedQuestion({
          detectedQuestionId: msg.detectedQuestionId,
          sessionId: msg.sessionId,
        });
        if (autoHintAfterQuestion()) {
          const sid = msg.sessionId;
          const qid = msg.detectedQuestionId;
          queueMicrotask(() => {
            void tryAutoFastHint(sid, qid);
          });
        }
      }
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
      if (msg.kind === "phase") {
        if (msg.detail === MOCK_ENGINE_IDLE_DETAIL) {
          setMockRunning(false);
        }
        if (msg.detail === DEEPGRAM_SESSION_IDLE_DETAIL) {
          setDeepgramRunning(false);
        }
      }
    });
    await invoke("register_stream_channels", {
      transcript: chT,
      hint: chH,
      cost: chC,
      status: chS,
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

  onCleanup(() => {
    void invoke("clear_stream_channels").catch(() => {});
  });

  async function stopMockEngine() {
    try {
      await invoke("mock_transcript_engine_stop");
    } catch {
      /* ignore */
    }
  }

  async function stopDeepgramStt() {
    try {
      await invoke("deepgram_stt_stop");
    } catch {
      /* ignore */
    }
  }

  async function stopAllSttEngines() {
    await stopMockEngine();
    await stopDeepgramStt();
  }

  async function emergencyStop() {
    setBusy(true);
    setError(null);
    try {
      await stopAllSttEngines();
      await invoke("clear_stream_channels");
      setStreamsReady(false);
      setMockRunning(false);
      setDeepgramRunning(false);
      resetLiveBuffers();
      setSessionUi("idle");
      chT = undefined;
      chH = undefined;
      chC = undefined;
      chS = undefined;
      await registerChannels();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function tryAutoFastHint(expectedSessionId: string, questionId: string) {
    if (!autoHintAfterQuestion()) {
      return;
    }
    const sid = sessionId().trim();
    if (!streamsReady() || sid !== expectedSessionId) {
      return;
    }
    if (!mockRunning() && !deepgramRunning()) {
      return;
    }
    if (hintBusy()) {
      return;
    }
    const det = lastDetectedQuestion();
    if (!det || det.detectedQuestionId !== questionId || det.sessionId !== sid) {
      return;
    }
    await runLlmHint(false);
  }

  async function runLlmHint(deepThink: boolean) {
    const sid = sessionId().trim();
    const det = lastDetectedQuestion();
    if (!streamsReady() || !sid || !det || det.sessionId !== sid) {
      return;
    }
    setHintBusy(true);
    setHintUiPhase("running");
    setHintErrorDetail(null);
    setError(null);
    try {
      await invoke("llm_run_hint", {
        sessionId: sid,
        detectedQuestionId: det.detectedQuestionId,
        deepThink,
      });
    } catch (e) {
      setHintUiPhase("failed");
      setHintErrorDetail(errorMessage(e));
      setError(errorMessage(e));
    } finally {
      setHintBusy(false);
    }
  }

  function setAutoHintEnabled(v: boolean) {
    setAutoHintAfterQuestion(v);
    saveAutoHintPreference(v);
  }

  async function runDemo() {
    setBusy(true);
    setError(null);
    try {
      await invoke("stream_emit_demo_fixture");
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  function canStartMockNow() {
    return (
      streamsReady() &&
      sessionId().trim().length > 0 &&
      !mockRunning() &&
      !deepgramRunning() &&
      !busy()
    );
  }

  function canStartDeepgramNow() {
    return canStartMockNow();
  }

  async function startDeepgramStt() {
    const sid = sessionId().trim();
    if (!sid || !streamsReady()) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await invoke("deepgram_stt_start", {
        sessionId: sid,
        wasapiLoopback: useWasapiLoopback(),
      });
      setDeepgramRunning(true);
      setSessionUi("live");
      saveLastSttEngine("deepgram");
      setLastSttEngine("deepgram");
    } catch (e) {
      setError(errorMessage(e));
      setDeepgramRunning(false);
    } finally {
      setBusy(false);
    }
  }

  async function stopDeepgramTranscript() {
    setBusy(true);
    setError(null);
    try {
      await stopDeepgramStt();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function startMockTranscript() {
    const sid = sessionId().trim();
    if (!sid || !streamsReady()) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await invoke("mock_transcript_engine_start", { sessionId: sid });
      setMockRunning(true);
      setSessionUi("live");
      saveLastSttEngine("mock");
      setLastSttEngine("mock");
    } catch (e) {
      setError(errorMessage(e));
      setMockRunning(false);
    } finally {
      setBusy(false);
    }
  }

  async function stopMockTranscript() {
    setBusy(true);
    setError(null);
    try {
      await stopMockEngine();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  function onStartSession() {
    if (!streamsReady() || sessionUi() !== "idle") {
      return;
    }
    setSessionUi("live");
    setError(null);
  }

  async function onPauseSession() {
    if (!mockRunning() && !deepgramRunning()) {
      return;
    }
    await stopAllSttEngines();
    setSessionUi("paused");
  }

  async function resumeSttFromPause() {
    if (sessionUi() !== "paused" || !streamsReady() || busy()) {
      return;
    }
    const kind = lastSttEngine();
    if (kind === "mock") {
      await startMockTranscript();
    } else if (kind === "deepgram") {
      await startDeepgramStt();
    }
  }

  async function toggleSttShortcut() {
    if (!streamsReady() || busy() || !sessionId().trim()) {
      return;
    }
    if (mockRunning() || deepgramRunning()) {
      await stopAllSttEngines();
      setSessionUi("paused");
      return;
    }
    if (sessionUi() === "paused") {
      await resumeSttFromPause();
      return;
    }
    if (sessionUi() === "live") {
      const last = lastSttEngine();
      if (last === "mock" && canStartMockNow()) {
        await startMockTranscript();
      } else if (last === "deepgram" && canStartDeepgramNow()) {
        await startDeepgramStt();
      }
      return;
    }
    if (sessionUi() === "idle") {
      const last = lastSttEngine();
      if (last === "mock" && canStartMockNow()) {
        await startMockTranscript();
      } else if (last === "deepgram" && canStartDeepgramNow()) {
        await startDeepgramStt();
      } else {
        onStartSession();
      }
    }
  }

  async function onEndSession() {
    await stopAllSttEngines();
    setSessionUi("idle");
    resetLiveBuffers();
    setError(null);
  }

  function llmHintShortcutAllowed() {
    return (
      streamsReady() &&
      sessionId().trim().length > 0 &&
      lastDetectedQuestion()?.sessionId === sessionId().trim() &&
      !hintBusy()
    );
  }

  function regenerateShortcutAllowed() {
    return (
      llmHintShortcutAllowed() &&
      (hintUiPhase() === "ready" || hintUiPhase() === "failed")
    );
  }

  const hintTypeLabel = () => {
    const line = [...lines()]
      .reverse()
      .find((l) => l.isDetectedQuestion && l.questionType && l.questionType.trim().length > 0);
    const t = line?.questionType?.trim();
    if (!t) {
      return null;
    }
    return t.charAt(0).toUpperCase() + t.slice(1);
  };

  const providerMini = () => {
    const s = status();
    if (s.provider && s.model) {
      return `${s.provider} · ${s.model}`;
    }
    return null;
  };

  const canRequestLlmHint = () =>
    streamsReady() &&
    sessionId().trim().length > 0 &&
    lastDetectedQuestion()?.sessionId === sessionId().trim() &&
    !hintBusy();

  const canRegenerate = () =>
    canRequestLlmHint() &&
    (hintUiPhase() === "ready" || hintUiPhase() === "failed");

  const showStopMock = () => mockRunning();
  const showStopDeepgram = () => deepgramRunning();

  const sttActive = () => mockRunning() || deepgramRunning();
  const lastSttLabel = () =>
    lastSttEngine() === "mock" ? "mock STT" : lastSttEngine() === "deepgram" ? "Deepgram" : null;

  const canPauseSession = () => sttActive() && streamsReady() && !busy();
  const canResumeSession = () =>
    sessionUi() === "paused" &&
    Boolean(lastSttEngine()) &&
    streamsReady() &&
    !busy() &&
    sessionId().trim().length > 0;
  const canStartSessionUi = () =>
    sessionUi() === "idle" && streamsReady() && !busy() && sessionId().trim().length > 0;
  const canEndSessionUi = () => streamsReady() && !busy() && sessionId().trim().length > 0;

  onMount(() => {
    void wireStreams();
    void loadProfilesAndSessions();

    const onKey = (ev: KeyboardEvent) => {
      if (keyboardEventTargetIsEditable(ev)) {
        return;
      }
      if (ev.key === "Escape") {
        ev.preventDefault();
        void emergencyStop();
        return;
      }
      if (!ev.ctrlKey || !ev.shiftKey || ev.repeat) {
        return;
      }
      const key = ev.key.length === 1 ? ev.key.toLowerCase() : ev.key;
      if (key === "s") {
        ev.preventDefault();
        void toggleSttShortcut();
        return;
      }
      if (key === "d") {
        ev.preventDefault();
        if (llmHintShortcutAllowed()) {
          void runLlmHint(true);
        }
        return;
      }
      if (key === "r") {
        ev.preventDefault();
        if (regenerateShortcutAllowed()) {
          void runLlmHint(false);
        }
        return;
      }
    };
    window.addEventListener("keydown", onKey);
    onCleanup(() => window.removeEventListener("keydown", onKey));
  });

  return (
    <div class="live-shell">
      <header class="live-shell-header">
        <h2 class="shell-heading">Live</h2>
        <p class="shell-lead live-shell-lead">
          Поток транскрипта и статусы — через IPC Channel. Mock и Deepgram используют одни и те же события и запись в SQLite
          (`transcript_chunk`).           Deepgram — WebSocket Nova-3; на Windows доступен WASAPI loopback или ручная подача{" "}
          <code>deepgram_stt_push_pcm</code> (PCM16 LE, mono, 16 kHz).
        </p>
      </header>

      <Show when={error()}>
        <p class="banner banner-err" role="alert">
          {error()}
        </p>
      </Show>

      <section class="live-mock-panel" aria-label="Транскрипт live">
        <h3 class="live-mock-title">Сессия для STT</h3>
        <p class="settings-muted">
          Выберите черновик или сессию из базы (создайте черновик в разделе «База знаний»). Старт mock или Deepgram выставит
          статус сессии <code>live</code> в SQLite. Одновременно может работать только один движок.
        </p>
        <Show
          when={profiles().length > 0}
          fallback={<p class="settings-muted">Нет профилей — сначала создайте профиль в базе знаний.</p>}
        >
          <div class="live-mock-row">
            <label class="field live-mock-field">
              <span class="field-label">Профиль</span>
              <select
                data-testid="live-profile-select"
                class="field-input"
                value={selectedProfileId() ?? ""}
                onChange={(ev) => {
                  const v = ev.currentTarget.value || null;
                  setSelectedProfileId(v);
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
            <label class="field live-mock-field">
              <span class="field-label">Сессия</span>
              <Show
                when={sessions().length > 0}
                fallback={<span class="settings-muted">Нет сессий</span>}
              >
                <select
                  data-testid="live-session-select"
                  class="field-input"
                  value={sessionId()}
                  onChange={(ev) => {
                  setSessionId(ev.currentTarget.value);
                  setLastDetectedQuestion(null);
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
              </Show>
            </label>
          </div>
          <Show when={sessions().length === 0}>
            <p class="settings-muted">У этого профиля нет сессий — создайте черновик в базе знаний.</p>
          </Show>
          <h4 class="live-stt-subtitle">Mock STT</h4>
          <div class="live-mock-actions">
            <button
              data-testid="live-start-mock"
              type="button"
              class="btn-primary"
              disabled={!canStartMockNow()}
              onClick={() => void startMockTranscript()}
            >
              Запустить mock STT
            </button>
            <button
              data-testid="live-stop-mock"
              type="button"
              class="shell-btn-add"
              disabled={!showStopMock() || busy()}
              onClick={() => void stopMockTranscript()}
            >
              Остановить mock
            </button>
          </div>
          <h4 class="live-stt-subtitle">Deepgram</h4>
          <p class="settings-muted">
            Нужен ключ в настройках. На Windows можно включить захват системного микса (WASAPI loopback) — тот же поток PCM,
            что и у команды <code>deepgram_stt_push_pcm</code>. Иначе аудио только вручную через push. Без аудио сессия может
            оборваться по таймаутам провайдера.
          </p>
          <label class="field live-mock-field live-loopback-check">
            <input
              data-testid="live-wasapi-toggle"
              type="checkbox"
              checked={useWasapiLoopback()}
              onChange={(ev) => setUseWasapiLoopback(ev.currentTarget.checked)}
            />
            <span class="settings-muted">Системный звук (WASAPI loopback), только Windows</span>
          </label>
          <div class="live-mock-actions">
            <button
              data-testid="live-start-deepgram"
              type="button"
              class="btn-primary"
              disabled={!canStartDeepgramNow()}
              onClick={() => void startDeepgramStt()}
            >
              Запустить Deepgram STT
            </button>
            <button
              data-testid="live-stop-deepgram"
              type="button"
              class="shell-btn-add"
              disabled={!showStopDeepgram() || busy()}
              onClick={() => void stopDeepgramTranscript()}
            >
              Остановить Deepgram
            </button>
          </div>
          <Show when={mockRunning()}>
            <p class="settings-muted" role="status">
              Mock STT выполняется… (между репликами можно нажать «Остановить mock» или Esc для аварийной остановки).
            </p>
          </Show>
          <Show when={deepgramRunning()}>
            <p class="settings-muted" role="status">
              Deepgram STT активен… статусы reconnect и ошибок приходят в панель снизу; по завершении воркера индикатор
              сбросится.
            </p>
          </Show>
        </Show>
      </section>

      <Show when={busy() && !streamsReady()}>
        <p class="settings-muted" role="status">
          Подключение каналов…
        </p>
      </Show>

      <div class="live-hint-options">
        <label class="live-auto-hint-check">
          <input
            data-testid="live-auto-hint-toggle"
            type="checkbox"
            checked={autoHintAfterQuestion()}
            onChange={(ev) => setAutoHintEnabled(ev.currentTarget.checked)}
          />
          <span class="settings-muted">
            Авто-подсказка (fast) после обнаружения вопроса, пока активен mock или Deepgram
          </span>
        </label>
      </div>

      <div class="live-layout">
        <TranscriptPanel lines={lines()} />
        <HintPanel
          typeLabel={hintTypeLabel()}
          answer={hint().answer}
          advice={hint().advice}
          providerLabel={providerMini()}
          hintPhase={hintUiPhase()}
          hintError={hintErrorDetail()}
          canRequestHint={canRequestLlmHint()}
          canRegenerate={canRegenerate()}
          hintBusy={hintBusy()}
          onFastHint={() => void runLlmHint(false)}
          onRegenerate={() => void runLlmHint(false)}
          onDeepThink={() => void runLlmHint(true)}
        />
      </div>

      <LiveControlBar
        status={status()}
        cost={cost()}
        streamsReady={streamsReady()}
        sessionBusy={busy()}
        sessionUi={sessionUi()}
        sttActive={sttActive()}
        lastSttLabel={lastSttLabel()}
        canStartSession={canStartSessionUi()}
        canPauseSession={canPauseSession()}
        canResumeSession={canResumeSession()}
        canEndSession={canEndSessionUi()}
        onStartSession={onStartSession}
        onPauseSession={() => void onPauseSession()}
        onResumeSession={() => void resumeSttFromPause()}
        onEndSession={() => void onEndSession()}
        onEmergencyStop={emergencyStop}
        onRunDemo={runDemo}
      />
    </div>
  );
}
