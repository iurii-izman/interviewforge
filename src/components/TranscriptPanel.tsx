import { For, Show } from "solid-js";
import type { TranscriptLine } from "../liveStreamApply";

export default function TranscriptPanel(props: { lines: TranscriptLine[] }) {
  return (
    <section class="live-panel live-panel-transcript" aria-label="Транскрипт" data-testid="live-transcript-panel">
      <header class="live-panel-header">
        <h2 class="live-panel-title">Транскрипт</h2>
        <p class="live-panel-caption">
          Partial → final из STT; строки с распознанным вопросом подсвечиваются после этапа детектора.
        </p>
      </header>
      <div class="transcript-scroll" role="log" aria-live="polite" data-testid="live-transcript-log">
        <Show when={props.lines.length === 0}>
          <p class="live-placeholder">Ожидание реплик…</p>
        </Show>
        <Show when={props.lines.length > 0}>
          <ShowLines lines={props.lines} />
        </Show>
      </div>
    </section>
  );
}

function ShowLines(props: { lines: TranscriptLine[] }) {
  return (
    <For each={props.lines}>
      {(line) => (
        <p
          data-testid={line.isDetectedQuestion ? "live-transcript-question" : undefined}
          class={`transcript-line ${line.isPartial ? "is-partial" : "is-final"}${line.isDetectedQuestion ? " is-question" : ""}`}
          data-speaker={line.speaker}
        >
          <span class="transcript-speaker">{line.speaker}</span>
          <span class="transcript-text">{line.text}</span>
        </p>
      )}
    </For>
  );
}
