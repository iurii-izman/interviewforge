import { createSignal, Show } from "solid-js";
import KnowledgeShell from "./KnowledgeShell";
import SettingsForm from "./SettingsForm";
import StreamDemoPanel from "./StreamDemoPanel";
import "./styles/globals.css";

export default function App() {
  const [tab, setTab] = createSignal<"data" | "streams" | "settings">("data");

  return (
    <main class="app">
      <header class="app-header app-header-wide">
        <h1 class="app-title">InterviewForge</h1>
        <p class="app-tagline">
          Локально: подготовка, live-подсказки и разбор. Провайдеры STT/LLM —
          только те, что вы настроите; ключи не попадают в SQLite.
        </p>
        <nav class="app-nav" aria-label="Разделы">
          <button
            type="button"
            class={`app-nav-btn ${tab() === "data" ? "is-active" : ""}`}
            onClick={() => setTab("data")}
          >
            Данные
          </button>
          <button
            type="button"
            class={`app-nav-btn ${tab() === "streams" ? "is-active" : ""}`}
            onClick={() => setTab("streams")}
          >
            Стримы
          </button>
          <button
            type="button"
            class={`app-nav-btn ${tab() === "settings" ? "is-active" : ""}`}
            onClick={() => setTab("settings")}
          >
            Настройки
          </button>
        </nav>
      </header>
      <Show when={tab() === "data"}>
        <KnowledgeShell />
      </Show>
      <Show when={tab() === "streams"}>
        <StreamDemoPanel />
      </Show>
      <Show when={tab() === "settings"}>
        <SettingsForm />
      </Show>
    </main>
  );
}
