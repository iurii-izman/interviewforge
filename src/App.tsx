import { getCurrentWindow } from "@tauri-apps/api/window";
import { createSignal, onCleanup, onMount, Show } from "solid-js";
import KnowledgeShell from "./KnowledgeShell";
import LiveShell from "./LiveShell";
import PracticeShell from "./PracticeShell";
import ReviewShell from "./ReviewShell";
import SettingsForm from "./SettingsForm";
import {
  keyboardEventTargetIsEditable,
  loadAlwaysOnTop,
  saveAlwaysOnTop,
} from "./sessionControlsStorage";
import "./styles/globals.css";

type AppMode = "live" | "knowledge" | "practice" | "review" | "settings";

export default function App() {
  const [mode, setMode] = createSignal<AppMode>("live");
  const [alwaysOnTop, setAlwaysOnTop] = createSignal(loadAlwaysOnTop());

  async function applyAlwaysOnTop(next: boolean) {
    setAlwaysOnTop(next);
    saveAlwaysOnTop(next);
    try {
      await getCurrentWindow().setAlwaysOnTop(next);
    } catch {
      /* offline / web-only preview */
    }
  }

  onMount(() => {
    void applyAlwaysOnTop(loadAlwaysOnTop());

    const onKey = (ev: KeyboardEvent) => {
      if (!ev.ctrlKey || !ev.shiftKey || ev.repeat) {
        return;
      }
      const k = ev.key.length === 1 ? ev.key.toLowerCase() : ev.key;
      if (k !== "h") {
        return;
      }
      if (keyboardEventTargetIsEditable(ev)) {
        return;
      }
      ev.preventDefault();
      const next = !loadAlwaysOnTop();
      void applyAlwaysOnTop(next);
    };
    window.addEventListener("keydown", onKey);
    onCleanup(() => window.removeEventListener("keydown", onKey));
  });

  return (
    <div class="app-frame">
      <aside class="app-rail" aria-label="Основная навигация">
        <div class="app-brand">
          <span class="app-brand-name">InterviewForge</span>
          <span class="app-brand-tag">данные локально</span>
        </div>
        <div class="app-rail-start" role="note">
          <p class="app-rail-start-title">С чего начать</p>
          <ol class="app-rail-start-list">
            <li>
              <strong>Настройки</strong> — URL LiteLLM и ключи (Deepgram для live STT; mock работает без ключа).
            </li>
            <li>
              <strong>База знаний</strong> — профиль и черновик сессии.
            </li>
            <li>
              <strong>Live</strong> или <strong>Практика</strong> — подсказки; в Live затем запуск STT.
            </li>
          </ol>
        </div>
        <nav class="app-rail-nav">
          <RailBtn
            label="Live"
            testId="rail-live"
            active={mode() === "live"}
            onClick={() => setMode("live")}
          />
          <RailBtn
            label="База знаний"
            testId="rail-knowledge"
            active={mode() === "knowledge"}
            onClick={() => setMode("knowledge")}
          />
          <RailBtn
            label="Практика"
            testId="rail-practice"
            active={mode() === "practice"}
            onClick={() => setMode("practice")}
          />
          <RailBtn
            label="Разбор"
            testId="rail-review"
            active={mode() === "review"}
            onClick={() => setMode("review")}
          />
          <RailBtn
            label="Настройки"
            testId="rail-settings"
            active={mode() === "settings"}
            onClick={() => setMode("settings")}
          />
        </nav>
        <label class="app-rail-always">
          <input
            data-testid="always-on-top-toggle"
            type="checkbox"
            checked={alwaysOnTop()}
            onChange={(ev) => void applyAlwaysOnTop(ev.currentTarget.checked)}
          />
          <span>Поверх остальных окон</span>
        </label>
        <p class="app-rail-hotkeys">
          Ctrl+Shift+H — поверх окон (когда курсор не в поле ввода).
        </p>
        <p class="app-rail-privacy">
          Данные профиля и сессий — на диске. Для STT/LLM текст и аудио обрабатываются у выбранных вами провайдеров; ключи — в
          хранилище ОС, не в SQLite. Соблюдайте правила платформы и законы о записи и использовании подсказок.
        </p>
      </aside>

      <div class="app-main">
        <Show when={mode() === "live"}>
          <LiveShell />
        </Show>
        <Show when={mode() === "knowledge"}>
          <KnowledgeShell />
        </Show>
        <Show when={mode() === "practice"}>
          <PracticeShell />
        </Show>
        <Show when={mode() === "review"}>
          <ReviewShell />
        </Show>
        <Show when={mode() === "settings"}>
          <SettingsForm />
        </Show>
      </div>
    </div>
  );
}

function RailBtn(props: { label: string; active: boolean; onClick: () => void; testId: string }) {
  return (
    <button
      type="button"
      data-testid={props.testId}
      class={`app-rail-btn ${props.active ? "is-active" : ""}`}
      aria-current={props.active ? "page" : undefined}
      onClick={props.onClick}
    >
      {props.label}
    </button>
  );
}
