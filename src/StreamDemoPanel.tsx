import { Channel, invoke } from "@tauri-apps/api/core";
import { createSignal, Show } from "solid-js";
import type {
  CostStreamEvent,
  HintStreamEvent,
  StatusStreamEvent,
  TranscriptStreamEvent,
} from "./contracts";
import { errorMessage } from "./contracts";

function pushLine(setter: (fn: (prev: string[]) => string[]) => void, line: string) {
  setter((prev) => {
    const next = [...prev, line];
    return next.length > 80 ? next.slice(-80) : next;
  });
}

export default function StreamDemoPanel() {
  const [registered, setRegistered] = createSignal(false);
  const [busy, setBusy] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);

  const [tLog, setTLog] = createSignal<string[]>([]);
  const [hLog, setHLog] = createSignal<string[]>([]);
  const [cLog, setCLog] = createSignal<string[]>([]);
  const [sLog, setSLog] = createSignal<string[]>([]);

  let chT: Channel<TranscriptStreamEvent> | undefined;
  let chH: Channel<HintStreamEvent> | undefined;
  let chC: Channel<CostStreamEvent> | undefined;
  let chS: Channel<StatusStreamEvent> | undefined;

  async function onRegister() {
    setError(null);
    setBusy(true);
    try {
      chT = new Channel<TranscriptStreamEvent>((msg) => {
        pushLine(setTLog, JSON.stringify(msg));
      });
      chH = new Channel<HintStreamEvent>((msg) => {
        pushLine(setHLog, JSON.stringify(msg));
      });
      chC = new Channel<CostStreamEvent>((msg) => {
        pushLine(setCLog, JSON.stringify(msg));
      });
      chS = new Channel<StatusStreamEvent>((msg) => {
        pushLine(setSLog, JSON.stringify(msg));
      });

      await invoke("register_stream_channels", {
        transcript: chT,
        hint: chH,
        cost: chC,
        status: chS,
      });
      setRegistered(true);
    } catch (e) {
      setError(errorMessage(e));
      setRegistered(false);
    } finally {
      setBusy(false);
    }
  }

  async function onClear() {
    setError(null);
    setBusy(true);
    try {
      await invoke("clear_stream_channels");
      setTLog([]);
      setHLog([]);
      setCLog([]);
      setSLog([]);
      setRegistered(false);
      chT = undefined;
      chH = undefined;
      chC = undefined;
      chS = undefined;
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function onDemo() {
    setError(null);
    setBusy(true);
    try {
      await invoke("stream_emit_demo_fixture");
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section class="shell stream-demo">
      <h2 class="shell-heading">Стримы (IPC Channel)</h2>
      <p class="shell-lead">
        Отдельные каналы для транскрипта, подсказок, стоимости и статуса. Демо-фикстура не пишет в SQLite и не
        вызывает STT/LLM.
      </p>

      <div class="shell-row stream-demo-actions">
        <button type="button" class="btn-primary" disabled={busy() || registered()} onClick={onRegister}>
          Подключить каналы
        </button>
        <button type="button" class="shell-btn-add" disabled={busy() || !registered()} onClick={onDemo}>
          Проиграть демо-последовательность
        </button>
        <button type="button" class="btn-secondary" disabled={busy() || !registered()} onClick={onClear}>
          Сбросить каналы
        </button>
      </div>

      <Show when={error()}>
        <p class="banner banner-err" role="alert">
          {error()}
        </p>
      </Show>

      <Show when={registered()}>
        <p class="settings-muted" role="status">
          Каналы активны — можно запускать демо.
        </p>
      </Show>

      <div class="stream-panels">
        <div class="stream-panel">
          <h3 class="stream-panel-title">Transcript</h3>
          <pre class="stream-pre">{tLog().join("\n")}</pre>
        </div>
        <div class="stream-panel">
          <h3 class="stream-panel-title">Hint</h3>
          <pre class="stream-pre">{hLog().join("\n")}</pre>
        </div>
        <div class="stream-panel">
          <h3 class="stream-panel-title">Cost</h3>
          <pre class="stream-pre">{cLog().join("\n")}</pre>
        </div>
        <div class="stream-panel">
          <h3 class="stream-panel-title">Status</h3>
          <pre class="stream-pre">{sLog().join("\n")}</pre>
        </div>
      </div>
    </section>
  );
}
