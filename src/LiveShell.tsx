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
import {
  DEEPGRAM_SESSION_IDLE_DETAIL,
  errorMessage,
  MOCK_ENGINE_IDLE_DETAIL,
  MOCK_SCRIPT_ERROR_DETAIL,
  MOCK_SCRIPT_FINISHED_DETAIL,
  MOCK_USER_STOPPED_DETAIL,
} from "./contracts";
import HintPanel from "./components/HintPanel";
import LiveControlBar from "./components/LiveControlBar";
import TranscriptPanel from "./components/TranscriptPanel";
import LiveInspectPanel, { type LastDetectedQuestionDebug } from "./LiveInspectPanel";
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
import {
  computeDeepgramPhase,
  computeMockPhase,
  phaseBadgeShort,
  sttBadgeClass,
  type SttEnginePhase,
  type SttPendingOp,
} from "./liveSttUi";
import {
  normalizeRetentionMode,
  retentionPresetLabel,
  RETENTION_PRESET_IDS,
  type RetentionPresetId,
} from "./retentionPolicy";

type SessionUi = "idle" | "live" | "paused";

/** Hint orchestration: idle → running (LLM) → ready | failed */
type HintUiPhase = "idle" | "running" | "ready" | "failed";

/** Last mock run end from backend status (not invoke failure). */
type MockRunExitTag = "user_stopped" | "error";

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
  const [lastDetectedQuestion, setLastDetectedQuestion] = createSignal<LastDetectedQuestionDebug | null>(null);
  const [hintBusy, setHintBusy] = createSignal(false);
  const [hintUiPhase, setHintUiPhase] = createSignal<HintUiPhase>("idle");
  const [hintErrorDetail, setHintErrorDetail] = createSignal<string | null>(null);
  const [autoHintAfterQuestion, setAutoHintAfterQuestion] = createSignal(loadAutoHintPreference());
  const [lastSttEngine, setLastSttEngine] = createSignal<LastSttEngine | null>(loadLastSttEngine());
  /** Start/stop IPC in flight for one engine (enables starting/stopping labels). */
  const [sttPendingOp, setSttPendingOp] = createSignal<SttPendingOp>(null);
  const [mockFailedDetail, setMockFailedDetail] = createSignal<string | null>(null);
  /** True after scripted mock run ends normally (`mock_script_finished`), until next mock start or idle/stop. */
  const [mockScriptFinished, setMockScriptFinished] = createSignal(false);
  /** Set when mock thread exits with stop vs runtime error (cleared on success path / new start). */
  const [mockRunExit, setMockRunExit] = createSignal<MockRunExitTag | null>(null);
  const [deepgramFailedDetail, setDeepgramFailedDetail] = createSignal<string | null>(null);
  const [sttLastNote, setSttLastNote] = createSignal(
    "Каналы готовы. Можно запустить mock или Deepgram — состояние каждого движка показано внизу.",
  );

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
    setMockFailedDetail(null);
    setMockScriptFinished(false);
    setMockRunExit(null);
    setDeepgramFailedDetail(null);
  }

  function sttEnginesActiveForHints() {
    return mockRunning() || deepgramRunning();
  }

  function mockPhase(): SttEnginePhase {
    return computeMockPhase(
      mockRunning(),
      busy(),
      sttPendingOp(),
      mockFailedDetail(),
      mockScriptFinished(),
    );
  }

  function deepgramPhase(): SttEnginePhase {
    return computeDeepgramPhase(deepgramRunning(), busy(), sttPendingOp(), deepgramFailedDetail());
  }

  function mockStartTitle() {
    if (!streamsReady()) {
      return "Сначала дождитесь подключения каналов.";
    }
    if (!sessionId().trim()) {
      return "Выберите сессию в списке.";
    }
    if (deepgramRunning()) {
      return "Сначала остановите Deepgram STT.";
    }
    if (mockRunning()) {
      return "Mock STT уже активен.";
    }
    if (busy()) {
      return "Дождитесь завершения текущей операции.";
    }
    return "";
  }

  function deepgramStartTitle() {
    if (!streamsReady()) {
      return "Сначала дождитесь подключения каналов.";
    }
    if (!sessionId().trim()) {
      return "Выберите сессию в списке.";
    }
    if (mockRunning()) {
      return "Сначала остановите mock STT.";
    }
    if (deepgramRunning()) {
      return "Deepgram STT уже активен.";
    }
    if (busy()) {
      return "Дождитесь завершения текущей операции.";
    }
    return "";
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

  async function onLiveRetentionChange(next: RetentionPresetId) {
    const sid = sessionId().trim();
    if (!sid) {
      return;
    }
    setError(null);
    try {
      await invoke("update_session_retention", { sessionId: sid, retentionMode: next });
      const pid = selectedProfileId();
      if (pid) {
        await loadSessionsForProfile(pid);
      }
    } catch (e) {
      setError(errorMessage(e));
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
          questionType: msg.questionType,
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
        const mockProv = msg.provider === "mock_stt" || msg.provider === "mock";
        if (mockProv && msg.detail === MOCK_SCRIPT_FINISHED_DETAIL) {
          setMockRunning(false);
          setMockScriptFinished(true);
          setMockRunExit(null);
          setSttLastNote(
            "Mock: сценарий завершён штатно (ожидаемый конец, не сбой). Можно запустить снова.",
          );
        }
        if (mockProv && msg.detail === MOCK_USER_STOPPED_DETAIL) {
          setMockRunning(false);
          setMockScriptFinished(false);
          setMockRunExit("user_stopped");
          setSttLastNote("Mock: остановлен по запросу (пауза / «Остановить mock» / общий стоп) — не ошибка.");
        }
        if (mockProv && msg.detail === MOCK_SCRIPT_ERROR_DETAIL) {
          setMockRunning(false);
          setMockScriptFinished(false);
          setMockRunExit("error");
          setSttLastNote(
            "Mock: сценарий прерван ошибкой (БД или канал). Подробности в stderr / строках `[mock]`.",
          );
        }
        if (mockProv && msg.detail === MOCK_ENGINE_IDLE_DETAIL) {
          setMockRunning(false);
          setMockScriptFinished(false);
          setMockRunExit("user_stopped");
          setSttLastNote("Mock: остановлен (совместимый статус). Считается запросом пользователя, если вы не видели ошибку.");
        }
        if (msg.detail === DEEPGRAM_SESSION_IDLE_DETAIL) {
          setDeepgramRunning(false);
        }
        if (msg.provider === "deepgram") {
          if (msg.phase === "stt_error" || msg.phase === "invalid_credentials") {
            setDeepgramFailedDetail(msg.detail ?? msg.phase);
            setSttLastNote(
              `Deepgram: ошибка (${msg.phase})${msg.detail ? ` — ${msg.detail}` : ""}`,
            );
          }
          if (msg.detail === "deepgram connected") {
            setDeepgramFailedDetail(null);
            setSttLastNote("Deepgram подключён, идёт поток распознавания.");
          }
        }
      }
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
      setSttLastNote("Каналы IPC подключены. Выберите сессию и движок STT.");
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
    setMockRunning(false);
    setMockScriptFinished(false);
    setDeepgramRunning(false);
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
      setSttPendingOp(null);
      setSttLastNote("Аварийная остановка: STT сброшен, каналы пересозданы.");
      resetLiveBuffers();
      setSessionUi("idle");
      chT = undefined;
      chH = undefined;
      chC = undefined;
      chS = undefined;
      await registerChannels();
      setSttLastNote("Каналы IPC переподключены после аварии.");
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
    if (!sttEnginesActiveForHints()) {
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
        params: {
          sessionId: sid,
          detectedQuestionId: det.detectedQuestionId,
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
    setSttPendingOp({ engine: "deepgram", kind: "start" });
    setError(null);
    setDeepgramFailedDetail(null);
    setSttLastNote("Запуск Deepgram: команда отправлена, ждём подключения…");
    try {
      await invoke("deepgram_stt_start", {
        sessionId: sid,
        wasapiLoopback: useWasapiLoopback(),
      });
      setDeepgramRunning(true);
      setMockScriptFinished(false);
      setMockRunExit(null);
      setSessionUi("live");
      saveLastSttEngine("deepgram");
      setLastSttEngine("deepgram");
      setSttLastNote("Deepgram: команда старта принята, идёт подключение WebSocket…");
    } catch (e) {
      const m = errorMessage(e);
      setError(m);
      setDeepgramRunning(false);
      setDeepgramFailedDetail(m);
      setSttLastNote(`Deepgram: не удалось запустить — ${m}`);
    } finally {
      setSttPendingOp(null);
      setBusy(false);
    }
  }

  async function stopDeepgramTranscript() {
    setBusy(true);
    setSttPendingOp({ engine: "deepgram", kind: "stop" });
    setError(null);
    setSttLastNote("Остановка Deepgram…");
    try {
      await stopDeepgramStt();
      setDeepgramRunning(false);
      setDeepgramFailedDetail(null);
      setSttLastNote("Deepgram остановлен.");
    } catch (e) {
      setError(errorMessage(e));
      setSttLastNote(`Остановка Deepgram: ошибка — ${errorMessage(e)}`);
    } finally {
      setSttPendingOp(null);
      setBusy(false);
    }
  }

  async function startMockTranscript() {
    const sid = sessionId().trim();
    if (!sid || !streamsReady()) {
      return;
    }
    setBusy(true);
    setSttPendingOp({ engine: "mock", kind: "start" });
    setError(null);
    setMockFailedDetail(null);
    setMockScriptFinished(false);
    setMockRunExit(null);
    setSttLastNote("Запуск короткого сценария mock STT…");
    try {
      await invoke("mock_transcript_engine_start", { sessionId: sid });
      setMockRunning(true);
      setSessionUi("live");
      saveLastSttEngine("mock");
      setLastSttEngine("mock");
      setSttLastNote(
        "Сценарий mock STT идёт: несколько реплик и паузы, затем штатное завершение (не бесконечный поток).",
      );
    } catch (e) {
      const m = errorMessage(e);
      setError(m);
      setMockRunning(false);
      setMockFailedDetail(m);
      setSttLastNote(`Mock STT: не удалось запустить — ${m}`);
    } finally {
      setSttPendingOp(null);
      setBusy(false);
    }
  }

  async function stopMockTranscript() {
    setBusy(true);
    setSttPendingOp({ engine: "mock", kind: "stop" });
    setError(null);
    setSttLastNote("Остановка mock STT…");
    try {
      await stopMockEngine();
      setMockRunning(false);
      setMockScriptFinished(false);
      setMockFailedDetail(null);
      setSttLastNote("Отправлен запрос остановки mock…");
    } catch (e) {
      setError(errorMessage(e));
      setSttLastNote(`Остановка mock STT: ошибка — ${errorMessage(e)}`);
    } finally {
      setSttPendingOp(null);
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
    setSttLastNote("Пауза: останавливаем STT…");
    await stopAllSttEngines();
    setSessionUi("paused");
    setSttLastNote("Пауза: STT остановлен. Нажмите «Возобновить STT» или выберите движок снова.");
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
      setSttLastNote("Пауза (горячая клавиша): останавливаем STT…");
      await stopAllSttEngines();
      setSessionUi("paused");
      setSttLastNote("Пауза: STT остановлен. Нажмите «Возобновить STT» или выберите движок снова.");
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
    setSttLastNote("Завершение сессии: остановка STT…");
    await stopAllSttEngines();
    setSessionUi("idle");
    resetLiveBuffers();
    setError(null);
    setSttLastNote("Сессия завершена, буферы сброшены.");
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

  const profileNameForInspect = () => {
    const pid = selectedProfileId();
    if (!pid) {
      return null;
    }
    return profiles().find((x) => x.id === pid)?.name ?? null;
  };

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
          Подсказки и транскрипт для выбранной сессии. Создайте <strong>профиль</strong> и <strong>черновик сессии</strong> в
          разделе «База знаний», выберите их здесь, нажмите <strong>«Подготовить Live»</strong>, затем запустите Mock или
          Deepgram STT. Соблюдайте правила платформы и законы о записи.
        </p>
        <p class="settings-muted live-shell-lead-tech">
          Технически: события — по IPC Channel; чанки пишутся в SQLite. Deepgram — Nova-3 по WebSocket; на Windows доступен
          WASAPI loopback или ручная подача <code>deepgram_stt_push_pcm</code> (PCM16 LE, mono, 16 kHz).
        </p>
      </header>

      <Show when={error()}>
        <p class="banner banner-err" role="alert">
          {error()}
        </p>
      </Show>

      <LiveInspectPanel
        streamsReady={streamsReady}
        busy={busy}
        sessionUi={sessionUi}
        sessionId={sessionId}
        selectedProfileId={selectedProfileId}
        profileName={profileNameForInspect}
        mockRunning={mockRunning}
        deepgramRunning={deepgramRunning}
        useWasapiLoopback={useWasapiLoopback}
        lastSttEngine={lastSttEngine}
        lines={lines}
        lastDetectedQuestion={lastDetectedQuestion}
        hint={hint}
        hintUiPhase={hintUiPhase}
        hintErrorDetail={hintErrorDetail}
        status={status}
        cost={cost}
      />

      <section class="live-mock-panel" aria-label="Транскрипт live">
        <h3 class="live-mock-title">Профиль, сессия и STT</h3>
        <p class="settings-muted">
          Черновик сессии создаётся в «База знаний». Запуск Mock или Deepgram переводит сессию в <code>live</code> в SQLite;
          одновременно активен только один движок STT.
        </p>
        <Show
          when={profiles().length > 0}
          fallback={
            <p class="empty-state-hint" data-testid="live-empty-no-profiles">
              Пока нет профилей. Откройте раздел <strong>«База знаний»</strong> в боковой панели и нажмите «Новый профиль»,
              затем создайте черновик сессии.
            </p>
          }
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
            <Show when={sessions().length > 0}>
              <label class="field live-mock-field live-mock-field-wide">
                <span class="field-label">Пресет хранения</span>
                <select
                  data-testid="live-retention-select"
                  class="field-input"
                  value={normalizeRetentionMode(
                    sessions().find((s) => s.id === sessionId())?.retentionMode ?? "default",
                  )}
                  onChange={(ev) => {
                    void onLiveRetentionChange(ev.currentTarget.value as RetentionPresetId);
                  }}
                >
                  <For each={[...RETENTION_PRESET_IDS]}>
                    {(id) => <option value={id}>{retentionPresetLabel(id)}</option>}
                  </For>
                </select>
              </label>
            </Show>
          </div>
          <Show when={sessions().length === 0}>
            <p class="settings-muted">У этого профиля нет сессий — создайте черновик в базе знаний.</p>
          </Show>
          <div class="live-stt-engine-strip" data-testid="live-stt-engine-strip" role="group" aria-label="Состояние движков STT">
            <span class={sttBadgeClass(mockPhase())} data-testid="live-stt-badge-mock">
              <span class="live-stt-badge-pip" aria-hidden="true" />
              <span>Mock · {phaseBadgeShort(mockPhase())}</span>
            </span>
            <span class={sttBadgeClass(deepgramPhase())} data-testid="live-stt-badge-deepgram">
              <span class="live-stt-badge-pip" aria-hidden="true" />
              <span>Deepgram · {phaseBadgeShort(deepgramPhase())}</span>
            </span>
          </div>
          <p class="live-stt-legend settings-muted">
            Точка: серый — выкл · жёлтая — запуск/стоп · зелёная — слушает · голубой — сценарий завершён · красная — ошибка
          </p>
          <p
            class={`live-stt-last-note settings-muted${busy() ? " live-stt-last-note--busy" : ""}`}
            data-testid="live-stt-last-note"
            role="status"
          >
            {sttLastNote()}
          </p>
          <div class="live-stt-section-head">
            <span class={`live-stt-section-pip live-stt-section-pip--${mockPhase()}`} aria-hidden="true" />
            <h4 class="live-stt-subtitle live-stt-subtitle--inline">Mock STT</h4>
          </div>
          <p class="live-mock-finite-note settings-muted">
            Встроенный <strong>короткий сценарий</strong> (не live-поток): после последней реплики движок сам останавливается — это ожидаемо.
          </p>
          <div class="live-mock-actions">
            <button
              data-testid="live-start-mock"
              type="button"
              class="btn-primary"
              disabled={!canStartMockNow()}
              title={mockStartTitle()}
              aria-busy={
                busy() && sttPendingOp()?.engine === "mock" && sttPendingOp()?.kind === "start"
              }
              onClick={() => void startMockTranscript()}
            >
              {mockPhase() === "starting" && sttPendingOp()?.engine === "mock"
                ? "Запуск mock…"
                : "Запустить mock STT"}
            </button>
            <button
              data-testid="live-stop-mock"
              type="button"
              class="shell-btn-add"
              disabled={!showStopMock() || busy()}
              title={
                !showStopMock()
                  ? "Mock STT сейчас не активен."
                  : busy()
                    ? "Дождитесь завершения операции."
                    : "Остановить демо-транскрипт"
              }
              aria-busy={
                busy() && sttPendingOp()?.engine === "mock" && sttPendingOp()?.kind === "stop"
              }
              onClick={() => void stopMockTranscript()}
            >
              {busy() && sttPendingOp()?.engine === "mock" && sttPendingOp()?.kind === "stop"
                ? "Остановка mock…"
                : "Остановить mock"}
            </button>
          </div>
          <Show when={mockRunExit() === "user_stopped"}>
            <p class="live-mock-diagnostics settings-muted" data-testid="live-mock-exit-user" role="status">
              <span class="live-mock-diagnostics-k">Mock остановлен:</span> запрос пользователя (пауза, «Остановить mock»,
              аварийный стоп). Не ошибка сценария.
            </p>
          </Show>
          <Show when={mockRunExit() === "error"}>
            <p
              class="live-mock-diagnostics live-mock-diagnostics--err settings-muted"
              data-testid="live-mock-exit-error"
              role="alert"
            >
              <span class="live-mock-diagnostics-k">Mock прерван:</span> ошибка при выполнении сценария (БД/IPC). См. stderr
              или логи с префиксом <code>[mock]</code>.
            </p>
          </Show>
          <div class="live-stt-section-head">
            <span class={`live-stt-section-pip live-stt-section-pip--${deepgramPhase()}`} aria-hidden="true" />
            <h4 class="live-stt-subtitle live-stt-subtitle--inline">Deepgram</h4>
          </div>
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
              title={deepgramStartTitle()}
              aria-busy={
                busy() &&
                sttPendingOp()?.engine === "deepgram" &&
                sttPendingOp()?.kind === "start"
              }
              onClick={() => void startDeepgramStt()}
            >
              {deepgramPhase() === "starting" && sttPendingOp()?.engine === "deepgram"
                ? "Запуск Deepgram…"
                : "Запустить Deepgram STT"}
            </button>
            <button
              data-testid="live-stop-deepgram"
              type="button"
              class="shell-btn-add"
              disabled={!showStopDeepgram() || busy()}
              title={
                !showStopDeepgram()
                  ? "Deepgram STT сейчас не активен."
                  : busy()
                    ? "Дождитесь завершения операции."
                    : "Остановить поток Deepgram"
              }
              aria-busy={
                busy() &&
                sttPendingOp()?.engine === "deepgram" &&
                sttPendingOp()?.kind === "stop"
              }
              onClick={() => void stopDeepgramTranscript()}
            >
              {busy() && sttPendingOp()?.engine === "deepgram" && sttPendingOp()?.kind === "stop"
                ? "Остановка Deepgram…"
                : "Остановить Deepgram"}
            </button>
          </div>
          <Show when={mockPhase() === "active"}>
            <p class="live-stt-hint live-stt-hint--on settings-muted" role="status" data-testid="live-mock-active-hint">
              Mock STT выполняется… (между репликами можно нажать «Остановить mock» или Esc для аварийной остановки).
            </p>
          </Show>
          <Show when={mockPhase() === "completed"}>
            <div class="live-mock-repeat-block" data-testid="live-mock-repeat-block">
              <p class="live-stt-hint live-stt-hint--completed settings-muted" role="status" data-testid="live-mock-completed-hint">
                Сценарий завершён штатно (не сбой). Тот же детерминированный набор реплик — для локальных прогонов и тестов.
              </p>
              <div class="live-mock-repeat-actions">
                <button
                  data-testid="live-rerun-mock"
                  type="button"
                  class="btn-primary"
                  disabled={!canStartMockNow()}
                  title={mockStartTitle()}
                  onClick={() => void startMockTranscript()}
                >
                  Запустить mock снова
                </button>
                <span class="live-mock-repeat-alt settings-muted">
                  То же действие: «Запустить mock STT» выше — один и тот же сценарий.
                </span>
              </div>
            </div>
          </Show>
          <Show when={mockPhase() === "failed" && mockFailedDetail()}>
            <p class="live-stt-hint live-stt-hint--err live-stt-engine-err settings-muted" role="alert" data-testid="live-mock-failed-hint">
              Mock STT: ошибка запуска — {mockFailedDetail()}
            </p>
          </Show>
          <Show when={deepgramPhase() === "active"}>
            <p class="live-stt-hint live-stt-hint--on settings-muted" role="status" data-testid="live-deepgram-active-hint">
              Deepgram STT активен… статусы reconnect и ошибок приходят в панель снизу; по завершении воркера индикатор
              сбросится.
            </p>
          </Show>
          <Show when={deepgramPhase() === "failed" && deepgramFailedDetail()}>
            <p class="live-stt-hint live-stt-hint--err live-stt-engine-err settings-muted" role="alert" data-testid="live-deepgram-failed-hint">
              Deepgram: сбой — {deepgramFailedDetail()}
            </p>
          </Show>
        </Show>
      </section>

      <Show when={busy() && !streamsReady()}>
        <p class="live-stt-streams-wait settings-muted" role="status">
          <span class="live-stt-streams-wait-pip" aria-hidden="true" />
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
        mockPhase={mockPhase()}
        deepgramPhase={deepgramPhase()}
        mockPhaseLabel={phaseBadgeShort(mockPhase())}
        deepgramPhaseLabel={phaseBadgeShort(deepgramPhase())}
        sttLastNote={sttLastNote()}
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
