import SettingsForm from "./SettingsForm";
import "./styles/globals.css";

export default function App() {
  return (
    <main class="app">
      <header class="app-header">
        <h1 class="app-title">InterviewForge</h1>
        <p class="app-tagline">
          Локально: подготовка, live-подсказки и разбор. Провайдеры STT/LLM —
          только те, что вы настроите; ключи не попадают в SQLite.
        </p>
      </header>
      <SettingsForm />
    </main>
  );
}
