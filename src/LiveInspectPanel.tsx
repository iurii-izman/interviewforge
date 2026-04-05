import { invoke } from "@tauri-apps/api/core";
import { createSignal, onMount, Show } from "solid-js";
import type { AppSettingsDto } from "./contracts";
import { loadLiveInspectOpen, saveLiveInspectOpen } from "./inspectDebugStorage";
import type { CostUiState, HintBuffers, StatusUiState, TranscriptLine } from "./liveStreamApply";
import type { LastSttEngine } from "./sessionControlsStorage";

const DEEPGRAM_LOG_HINT =
  "Windows: %LOCALAPPDATA%\\com.interviewforge.app\\logs\\deepgram-runtime.log (файл создаётся при реальном запуске Deepgram в Tauri).";

export type LastDetectedQuestionDebug = {
  detectedQuestionId: string;
  sessionId: string;
  questionType: string;
};

type Props = {
  streamsReady: () => boolean;
  busy: () => boolean;
  sessionUi: () => "idle" | "live" | "paused";
  sessionId: () => string;
  selectedProfileId: () => string | null;
  profileName: () => string | null;
  mockRunning: () => boolean;
  deepgramRunning: () => boolean;
  useWasapiLoopback: () => boolean;
  lastSttEngine: () => LastSttEngine | null;
  lines: () => TranscriptLine[];
  lastDetectedQuestion: () => LastDetectedQuestionDebug | null;
  hint: () => HintBuffers;
  hintUiPhase: () => string;
  hintErrorDetail: () => string | null;
  status: () => StatusUiState;
  cost: () => CostUiState;
};

type KeyPresence = {
  settings: AppSettingsDto | null;
  deepgramKeyPresent: boolean | null;
  litellmKeyPresent: boolean | null;
  loadError: string | null;
};

function activeSttLabel(p: Props): string {
  if (p.mockRunning()) {
    return "mock";
  }
  if (p.deepgramRunning()) {
    return "deepgram";
  }
  return "нет";
}

function buildInspectSummary(p: Props, keys: KeyPresence): string {
  const s = keys.settings;
  const lines = p.lines();
  const partial = lines.filter((l) => l.isPartial).length;
  const lastCost = p.cost().lastLineItems.at(-1);
  const dq = p.lastDetectedQuestion();
  return [
    `InterviewForge inspect · app ${__APP_VERSION__}`,
    `automation_mode: ${__AUTOMATION_MODE__}`,
    `streams_ready: ${p.streamsReady()}`,
    `session_ui: ${p.sessionUi()}`,
    `session_id: ${p.sessionId() || "(пусто)"}`,
    `profile: ${p.profileName() ?? p.selectedProfileId() ?? "(нет)"}`,
    `stt_active: ${activeSttLabel(p)}`,
    `last_stt_engine_pref: ${p.lastSttEngine() ?? "(нет)"}`,
    `wasapi_loopback_intent: ${p.useWasapiLoopback()}`,
    `transcript_lines: ${lines.length} (partial ${partial})`,
    dq
      ? `last_question_id: ${dq.detectedQuestionId} type: ${dq.questionType || "?"} session: ${dq.sessionId}`
      : "last_question: (нет)",
    `hint_phase: ${p.hintUiPhase()} hint_id: ${p.hint().hintId ?? "(нет)"}`,
    p.hintErrorDetail() ? `hint_error: ${p.hintErrorDetail()}` : null,
    `status_phase: ${p.status().phase} detail: ${p.status().detail ?? "(нет)"}`,
    `status_provider_model: ${p.status().provider ?? "?"} · ${p.status().model ?? "?"}`,
    `cost_total_usd: ${p.cost().totalUsd ?? "(нет)"}`,
    lastCost
      ? `last_cost_line: ${lastCost.eventType} ${lastCost.model} ~$${lastCost.amountUsd}`
      : "last_cost_line: (нет)",
    s
      ? `litellm_base_url: ${s.litellmBaseUrl}\nmodels: hint=${s.defaultHintModel} classifier=${s.defaultClassifierModel} deep=${s.defaultDeepThinkModel}`
      : "settings: (не загружены)",
    keys.deepgramKeyPresent === null
      ? null
      : `credential_present: deepgram=${keys.deepgramKeyPresent} litellm_proxy=${keys.litellmKeyPresent}`,
    keys.loadError ? `inspect_load_error: ${keys.loadError}` : null,
  ]
    .filter(Boolean)
    .join("\n");
}

export default function LiveInspectPanel(p: Props) {
  const [open, setOpen] = createSignal(loadLiveInspectOpen());
  const [keys, setKeys] = createSignal<KeyPresence>({
    settings: null,
    deepgramKeyPresent: null,
    litellmKeyPresent: null,
    loadError: null,
  });
  const [diagBusy, setDiagBusy] = createSignal(false);
  const [copyBanner, setCopyBanner] = createSignal<string | null>(null);

  async function refreshDiagnostics() {
    setDiagBusy(true);
    setKeys((prev) => ({ ...prev, loadError: null }));
    try {
      const s = await invoke<AppSettingsDto>("load_app_settings");
      const dg = await invoke<boolean>("credential_present", { slot: "deepgramApiKey" });
      const ll = await invoke<boolean>("credential_present", { slot: "litellmApiKey" });
      setKeys({
        settings: s,
        deepgramKeyPresent: dg,
        litellmKeyPresent: ll,
        loadError: null,
      });
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      setKeys((prev) => ({ ...prev, loadError: msg }));
    } finally {
      setDiagBusy(false);
    }
  }

  onMount(() => {
    if (open()) {
      void refreshDiagnostics();
    }
  });

  function toggle(next: boolean) {
    setOpen(next);
    saveLiveInspectOpen(next);
    if (next) {
      void refreshDiagnostics();
    }
    setCopyBanner(null);
  }

  async function copyText(label: string, text: string) {
    try {
      await navigator.clipboard.writeText(text);
      setCopyBanner(`${label}: скопировано в буфер.`);
    } catch {
      setCopyBanner("Не удалось скопировать (разрешения браузера).");
    }
  }

  return (
    <section class="live-inspect-wrap" aria-label="Диагностика Live">
      <label class="live-inspect-toggle-label">
        <input
          data-testid="live-inspect-toggle"
          type="checkbox"
          checked={open()}
          onChange={(ev) => toggle(ev.currentTarget.checked)}
        />
        <span>Режим диагностики Live (для отладки и поддержки; без секретов в интерфейсе)</span>
      </label>

      <Show when={open()}>
        <div class="live-inspect-panel" data-testid="live-inspect-panel">
          <p class="live-inspect-lead settings-muted">
            Локальные факты о текущем экране и последних событиях каналов. Не заменяет полные отчёты PowerShell (
            <code>runtime-b02-report</code>, <code>observability-report</code>) — см. <code>docs/runtime-bringup.md</code>.
          </p>
          <Show when={__AUTOMATION_MODE__}>
            <p class="live-inspect-badge" data-testid="live-inspect-automation-badge" role="status">
              AUTOMATION_MODE=1 (mock IPC, не реальный Tauri)
            </p>
          </Show>

          <dl class="live-inspect-dl">
            <dt>Версия приложения</dt>
            <dd>{__APP_VERSION__}</dd>
            <dt>Каналы IPC</dt>
            <dd>{p.streamsReady() ? "подключены" : "не готовы"}</dd>
            <dt>UI сессии</dt>
            <dd>{p.sessionUi()}</dd>
            <dt>Session id</dt>
            <dd class="live-inspect-mono">{p.sessionId() || "—"}</dd>
            <dt>Профиль</dt>
            <dd>{p.profileName() ?? p.selectedProfileId() ?? "—"}</dd>
            <dt>Активный STT</dt>
            <dd>{activeSttLabel(p)}</dd>
            <dt>Последний выбранный движок</dt>
            <dd>{p.lastSttEngine() ?? "—"}</dd>
            <dt>WASAPI loopback (намерение)</dt>
            <dd>{p.useWasapiLoopback() ? "да" : "нет"}</dd>
            <dt>Транскрипт (строки)</dt>
            <dd>
              всего {p.lines().length}, partial {p.lines().filter((l) => l.isPartial).length}
            </dd>
            <dt>Последний вопрос</dt>
            <dd class="live-inspect-mono">
              {p.lastDetectedQuestion()
                ? `${p.lastDetectedQuestion()!.detectedQuestionId.slice(0, 8)}… · тип: ${
                    p.lastDetectedQuestion()!.questionType || "?"
                  }`
                : "—"}
            </dd>
            <dt>Подсказка (hint)</dt>
            <dd>
              фаза: {p.hintUiPhase()}
              {p.hint().hintId ? ` · id: ${p.hint().hintId!.slice(0, 8)}…` : ""}
              {p.hintErrorDetail() ? ` · ошибка: ${p.hintErrorDetail()}` : ""}
            </dd>
            <dt>Последний status</dt>
            <dd>
              {p.status().phase}
              {p.status().detail ? ` · ${p.status().detail}` : ""}
              <br />
              <span class="settings-muted">
                {p.status().provider ?? "—"} · {p.status().model ?? "—"}
              </span>
            </dd>
            <dt>Стоимость сессии (оценка)</dt>
            <dd>
              {p.cost().totalUsd != null ? `$${p.cost().totalUsd!.toFixed(4)} ${p.cost().currency}` : "—"}
            </dd>
            <dt>Последний cost lineItem</dt>
            <dd class="live-inspect-mono">
              {(() => {
                const li = p.cost().lastLineItems.at(-1);
                return li
                  ? `${li.eventType} · ${li.provider} · ${li.model} · $${li.amountUsd.toFixed(4)}`
                  : "—";
              })()}
            </dd>
            <dt>LiteLLM base URL</dt>
            <dd class="live-inspect-mono">{keys().settings?.litellmBaseUrl ?? "(обновите)"}</dd>
            <dt>Модели по умолчанию</dt>
            <dd class="live-inspect-mono">
              {keys().settings
                ? `hint: ${keys().settings!.defaultHintModel}\nclassifier: ${keys().settings!.defaultClassifierModel}\ndeep: ${keys().settings!.defaultDeepThinkModel}`
                : "—"}
            </dd>
            <dt>Ключи в Credential Manager</dt>
            <dd>
              Deepgram:{" "}
              {keys().deepgramKeyPresent === null ? "?" : keys().deepgramKeyPresent ? "есть запись" : "нет"}
              <br />
              LiteLLM proxy:{" "}
              {keys().litellmKeyPresent === null ? "?" : keys().litellmKeyPresent ? "есть запись" : "нет"}
            </dd>
          </dl>

          <Show when={keys().loadError}>
            <p class="banner banner-err" role="alert">
              {keys().loadError}
            </p>
          </Show>

          <p class="live-inspect-log-hint settings-muted">
            Лог Deepgram (только реальный Tauri): {DEEPGRAM_LOG_HINT}
          </p>

          <div class="live-inspect-actions">
            <button
              type="button"
              class="shell-btn-add"
              data-testid="live-inspect-refresh"
              disabled={diagBusy()}
              onClick={() => void refreshDiagnostics()}
            >
              {diagBusy() ? "Загрузка…" : "Обновить настройки / ключи"}
            </button>
            <button
              type="button"
              class="shell-btn-add"
              data-testid="live-inspect-copy-session"
              disabled={!p.sessionId().trim()}
              onClick={() => void copyText("Session id", p.sessionId().trim())}
            >
              Копировать session id
            </button>
            <button
              type="button"
              class="shell-btn-add"
              data-testid="live-inspect-copy-summary"
              onClick={() => void copyText("Сводка", buildInspectSummary(p, keys()))}
            >
              Копировать сводку
            </button>
          </div>
          <Show when={copyBanner()}>
            <p class="banner banner-ok" role="status">
              {copyBanner()}
            </p>
          </Show>
        </div>
      </Show>
    </section>
  );
}
