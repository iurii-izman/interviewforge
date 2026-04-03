import { Show } from "solid-js";

export default function HintPanel(props: {
  typeLabel: string | null;
  answer: string;
  advice: string;
  providerLabel: string | null;
  canRequestHint?: boolean;
  hintBusy?: boolean;
  onFastHint?: () => void;
  onDeepThink?: () => void;
}) {
  return (
    <section class="live-panel live-panel-hint" aria-label="Подсказка">
      <header class="live-panel-header live-panel-header-inline">
        <h2 class="live-panel-title">Подсказка</h2>
        <Show when={props.typeLabel}>
          <span class="hint-type-badge">{props.typeLabel}</span>
        </Show>
        <Show when={props.providerLabel}>
          <span class="hint-provider-badge" title="Провайдер и модель для последнего статуса">
            {props.providerLabel}
          </span>
        </Show>
      </header>
      <div class="hint-body">
        <div class="hint-section">
          <h3 class="hint-section-label">[ANSWER]</h3>
          <Show
            when={props.answer.trim().length > 0}
            fallback={<p class="live-placeholder">Ответ появится потоком из LLM.</p>}
          >
            <pre class="hint-pre">{props.answer}</pre>
          </Show>
        </div>
        <div class="hint-section">
          <h3 class="hint-section-label">[ADVICE]</h3>
          <Show
            when={props.advice.trim().length > 0}
            fallback={<p class="live-placeholder">Совет по подаче — одна короткая строка.</p>}
          >
            <p class="hint-advice">{props.advice}</p>
          </Show>
        </div>
      </div>
      <Show
        when={props.onFastHint && props.onDeepThink}
        fallback={
          <p class="hint-actions-note">
            Запустите mock или Deepgram и дождитесь маркера вопроса — затем можно запросить подсказку (нужен LiteLLM).
          </p>
        }
      >
        <div class="hint-actions-row">
          <button
            type="button"
            class="btn-primary"
            disabled={!props.canRequestHint || props.hintBusy}
            onClick={() => props.onFastHint?.()}
          >
            Подсказка (fast)
          </button>
          <button
            type="button"
            class="shell-btn-add"
            disabled={!props.canRequestHint || props.hintBusy}
            onClick={() => props.onDeepThink?.()}
          >
            Deep Think
          </button>
        </div>
      </Show>
    </section>
  );
}
