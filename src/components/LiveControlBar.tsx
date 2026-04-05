import { Show } from "solid-js";
import type { CostUiState, StatusUiState } from "../liveStreamApply";
import { sttBadgeClass, type SttEnginePhase } from "../liveSttUi";

function statusPresentation(phase: string): { dot: string; label: string } {
  const p = phase.toLowerCase();
  if (p === "recording") {
    return { dot: "status-dot-rec", label: "Запись" };
  }
  if (p === "listening") {
    return { dot: "status-dot-listen", label: "Прослушивание" };
  }
  if (p === "thinking") {
    return { dot: "status-dot-think", label: "Обдумывание" };
  }
  if (p === "reconnecting") {
    return { dot: "status-dot-warn", label: "Переподключение" };
  }
  if (p.includes("rate") && p.includes("limit")) {
    return { dot: "status-dot-warn", label: "Ограничение запросов" };
  }
  if (p.includes("credential") || p === "invalid_credentials") {
    return { dot: "status-dot-err", label: "Неверные учётные данные" };
  }
  if (p === "stt_error") {
    return { dot: "status-dot-err", label: "Ошибка STT" };
  }
  if (p === "idle") {
    return { dot: "status-dot-idle", label: "Сессия не запущена" };
  }
  return { dot: "status-dot-idle", label: phase };
}

export type LiveSessionUi = "idle" | "live" | "paused";

export default function LiveControlBar(props: {
  status: StatusUiState;
  cost: CostUiState;
  streamsReady: boolean;
  sessionBusy: boolean;
  sessionUi: LiveSessionUi;
  sttActive: boolean;
  lastSttLabel: string | null;
  mockPhase: SttEnginePhase;
  deepgramPhase: SttEnginePhase;
  /** Short phase label from `phaseBadgeShort` (Mock / Deepgram lifecycle). */
  mockPhaseLabel: string;
  deepgramPhaseLabel: string;
  /** Last explicit STT user/backend action line (mirrors Live panel). */
  sttLastNote: string;
  canStartSession: boolean;
  canPauseSession: boolean;
  canResumeSession: boolean;
  canEndSession: boolean;
  onStartSession: () => void;
  onPauseSession: () => void;
  onResumeSession: () => void;
  onEndSession: () => void;
  onEmergencyStop: () => void | Promise<void>;
  onRunDemo: () => void;
}) {
  const pres = () => statusPresentation(props.status.phase);
  const providerLine = () => {
    const prov = props.status.provider;
    const model = props.status.model;
    if (!prov && !model) {
      return "—";
    }
    if (prov && model) {
      return `${prov} · ${model}`;
    }
    return prov ?? model ?? "—";
  };
  const costLine = () => {
    const t = props.cost.totalUsd;
    if (t === null || Number.isNaN(t)) {
      return "Оценка стоимости: —";
    }
    return `Оценка стоимости сессии: $${t.toFixed(4)} ${props.cost.currency}`;
  };

  const sessionLine = () => {
    const u =
      props.sessionUi === "idle"
        ? "ожидание"
        : props.sessionUi === "live"
          ? "активна"
          : "пауза";
    const stt = props.sttActive ? "STT вкл." : "STT выкл.";
    const mem = props.lastSttLabel ? ` · последний движок: ${props.lastSttLabel}` : "";
    return `Сессия: ${u} · ${stt}${mem}`;
  };

  return (
    <footer class="live-control-bar">
      <p class="live-session-control-line" role="status">
        {sessionLine()}
      </p>
      <div class="live-stt-footer-chips settings-muted" role="status" data-testid="live-stt-engine-footer">
        <span class={sttBadgeClass(props.mockPhase)}>
          <span class="live-stt-badge-pip" aria-hidden="true" />
          <span>Mock · {props.mockPhaseLabel}</span>
        </span>
        <span class={sttBadgeClass(props.deepgramPhase)}>
          <span class="live-stt-badge-pip" aria-hidden="true" />
          <span>Deepgram · {props.deepgramPhaseLabel}</span>
        </span>
      </div>
      <p
        class={`live-stt-footer-note settings-muted${props.sessionBusy ? " live-stt-footer-note--busy" : ""}`}
        data-testid="live-stt-footer-note"
        role="status"
      >
        {props.sttLastNote}
      </p>
      <div class="live-control-session">
        <button
          data-testid="live-start-session"
          type="button"
          class="btn-primary"
          disabled={!props.canStartSession}
          onClick={() => props.onStartSession()}
          title="Включает режим Live для выбранной сессии без запуска STT. Затем запустите Mock или Deepgram или используйте Ctrl+Shift+S."
        >
          Подготовить Live
        </button>
        <button
          data-testid="live-resume-session"
          type="button"
          class="shell-btn-add"
          disabled={!props.canResumeSession}
          onClick={() => props.onResumeSession()}
          title="Возобновить последний mock или Deepgram после паузы."
        >
          Возобновить STT
        </button>
        <button
          data-testid="live-pause-session"
          type="button"
          class="shell-btn-add"
          disabled={!props.canPauseSession}
          onClick={() => props.onPauseSession()}
          title={
            !props.canPauseSession && !props.sttActive
              ? "Сначала запустите mock или Deepgram STT."
              : props.sessionBusy
                ? "Дождитесь завершения операции STT."
                : "Остановить mock/Deepgram, оставить сессию на паузе."
          }
        >
          Пауза
        </button>
        <button
          data-testid="live-end-session"
          type="button"
          class="btn-secondary"
          disabled={!props.canEndSession}
          onClick={() => props.onEndSession()}
          title="Остановить STT, сбросить буферы подсказки и транскрипта."
        >
          Завершить
        </button>
        <button
          data-testid="live-emergency-stop"
          type="button"
          class="btn-danger"
          onClick={() => void props.onEmergencyStop()}
          title="Останавливает STT, сбрасывает IPC-каналы и переподключает их. Esc на экране Live."
        >
          Аварийная остановка
        </button>
      </div>

      <p class="live-hotkey-hint">
        Горячие клавиши (окно в фокусе, не в поле ввода):{" "}
        <kbd>Esc</kbd> — авария; <kbd>Ctrl+Shift+S</kbd> — стоп/старт STT; <kbd>Ctrl+Shift+D</kbd> — Deep Think;{" "}
        <kbd>Ctrl+Shift+R</kbd> — перегенерация. <kbd>Ctrl+Shift+H</kbd> — поверх окон (см. боковую панель).
      </p>

      <div class="live-control-transparency">
        <div class={`status-pill ${pres().dot}`} role="status" data-testid="live-status-pill">
          <span class="status-dot" aria-hidden />
          <span class="status-label">{pres().label}</span>
          <Show when={props.status.detail}>
            <span class="status-detail">· {props.status.detail}</span>
          </Show>
        </div>
        <div class="transparency-row">
          <span class="transparency-key">Провайдер / модель</span>
          <span class="transparency-val" data-testid="live-provider-line">{providerLine()}</span>
        </div>
        <div class="transparency-row">
          <span class="transparency-key">Стоимость</span>
          <span class="transparency-val" data-testid="live-cost-line">{costLine()}</span>
        </div>
      </div>

      <div class="live-control-demo">
        <button
          data-testid="live-demo-stream"
          type="button"
          class="shell-btn-add"
          disabled={!props.streamsReady || props.sessionBusy}
          onClick={() => props.onRunDemo()}
        >
          Демо-поток
        </button>
        <p class="demo-note">
          Вызывает <code>stream_emit_demo_fixture</code> — без STT/LLM и без записи в SQLite.
        </p>
      </div>
    </footer>
  );
}
