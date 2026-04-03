import { Show } from "solid-js";
import type { CostUiState, StatusUiState } from "../liveStreamApply";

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

export default function LiveControlBar(props: {
  status: StatusUiState;
  cost: CostUiState;
  streamsReady: boolean;
  sessionBusy: boolean;
  onStartSession: () => void;
  onPauseSession: () => void;
  onEndSession: () => void;
  onEmergencyStop: () => void;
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

  return (
    <footer class="live-control-bar">
      <div class="live-control-session">
        <button
          type="button"
          class="btn-primary"
          disabled={!props.streamsReady || props.sessionBusy}
          onClick={() => props.onStartSession()}
        >
          Старт сессии
        </button>
        <button
          type="button"
          class="shell-btn-add"
          disabled={!props.streamsReady || props.sessionBusy}
          onClick={() => props.onPauseSession()}
        >
          Пауза
        </button>
        <button
          type="button"
          class="btn-secondary"
          disabled={!props.streamsReady || props.sessionBusy}
          onClick={() => props.onEndSession()}
        >
          Завершить
        </button>
        <button
          type="button"
          class="btn-danger"
          onClick={() => props.onEmergencyStop()}
          title="Сбрасывает локальный поток и отключает каналы. Также: клавиша Esc на этом экране."
        >
          Аварийная остановка
        </button>
      </div>

      <div class="live-control-transparency">
        <div class={`status-pill ${pres().dot}`} role="status">
          <span class="status-dot" aria-hidden />
          <span class="status-label">{pres().label}</span>
          <Show when={props.status.detail}>
            <span class="status-detail">· {props.status.detail}</span>
          </Show>
        </div>
        <div class="transparency-row">
          <span class="transparency-key">Провайдер / модель</span>
          <span class="transparency-val">{providerLine()}</span>
        </div>
        <div class="transparency-row">
          <span class="transparency-key">Стоимость</span>
          <span class="transparency-val">{costLine()}</span>
        </div>
      </div>

      <div class="live-control-demo">
        <button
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
