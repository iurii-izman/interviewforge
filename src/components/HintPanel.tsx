import { Show } from "solid-js";

export default function HintPanel(props: {
  typeLabel: string | null;
  answer: string;
  advice: string;
  providerLabel: string | null;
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
      <p class="hint-actions-note">
        Кнопки «Перегенерировать» и «Deep Think» подключатся вместе с LiteLLM.
      </p>
    </section>
  );
}
