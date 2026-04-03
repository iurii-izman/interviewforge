import { createSignal, Show } from "solid-js";
import KnowledgeShell from "./KnowledgeShell";
import LiveShell from "./LiveShell";
import PracticeShell from "./PracticeShell";
import ReviewShell from "./ReviewShell";
import SettingsForm from "./SettingsForm";
import "./styles/globals.css";

type AppMode = "live" | "knowledge" | "practice" | "review" | "settings";

export default function App() {
  const [mode, setMode] = createSignal<AppMode>("live");

  return (
    <div class="app-frame">
      <aside class="app-rail" aria-label="Основная навигация">
        <div class="app-brand">
          <span class="app-brand-name">InterviewForge</span>
          <span class="app-brand-tag">локально-first</span>
        </div>
        <nav class="app-rail-nav">
          <RailBtn
            label="Live"
            active={mode() === "live"}
            onClick={() => setMode("live")}
          />
          <RailBtn
            label="База знаний"
            active={mode() === "knowledge"}
            onClick={() => setMode("knowledge")}
          />
          <RailBtn
            label="Практика"
            active={mode() === "practice"}
            onClick={() => setMode("practice")}
          />
          <RailBtn
            label="Разбор"
            active={mode() === "review"}
            onClick={() => setMode("review")}
          />
          <RailBtn
            label="Настройки"
            active={mode() === "settings"}
            onClick={() => setMode("settings")}
          />
        </nav>
        <p class="app-rail-privacy">
          Данные профиля и сессий — на диске. Для STT/LLM текст и аудио обрабатываются у выбранных провайдеров; ключи — в
          хранилище ОС, не в SQLite.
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

function RailBtn(props: { label: string; active: boolean; onClick: () => void }) {
  return (
    <button
      type="button"
      class={`app-rail-btn ${props.active ? "is-active" : ""}`}
      onClick={props.onClick}
    >
      {props.label}
    </button>
  );
}
