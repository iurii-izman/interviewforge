import { Show } from "solid-js";

export type LiveHintPhase = "idle" | "running" | "ready" | "failed";

export default function HintPanel(props: {
  typeLabel: string | null;
  answer: string;
  advice: string;
  providerLabel: string | null;
  hintPhase: LiveHintPhase;
  hintError: string | null;
  /** Live uses transcript-driven hints; practice uses typed questions (copy + placeholders). */
  surface?: "live" | "practice";
  canRequestHint?: boolean;
  canRegenerate?: boolean;
  hintBusy?: boolean;
  onFastHint?: () => void;
  onRegenerate?: () => void;
  onDeepThink?: () => void;
}) {
  const surface = () => props.surface ?? "live";
  const phaseNote = () => {
    if (props.hintBusy || props.hintPhase === "running") {
      return "Запрос к LiteLLM… (ответ появится по частям)";
    }
    if (props.hintPhase === "failed" && props.hintError) {
      return props.hintError;
    }
    if (props.hintPhase === "ready") {
      return surface() === "practice"
        ? "Подсказка готова. Можно перегенерировать или запросить Deep Think для того же зафиксированного вопроса."
        : "Подсказка готова. Можно перегенерировать или запросить Deep Think.";
    }
    return null;
  };

  const showFast = () =>
    Boolean(props.onFastHint) &&
    Boolean(props.canRequestHint) &&
    !props.hintBusy &&
    props.hintPhase === "idle";

  return (
    <section class="live-panel live-panel-hint" aria-label="Подсказка" data-testid={`hint-panel-${surface()}`}>
      <header class="live-panel-header live-panel-header-inline">
        <h2 class="live-panel-title">Подсказка</h2>
        <Show when={props.typeLabel}>
          <span class="hint-type-badge" data-testid={`hint-type-${surface()}`}>{props.typeLabel}</span>
        </Show>
        <Show when={props.providerLabel}>
          <span class="hint-provider-badge" data-testid={`hint-provider-${surface()}`} title="Провайдер и модель для последнего статуса">
            {props.providerLabel}
          </span>
        </Show>
      </header>

      <Show when={phaseNote()}>
          <p
            data-testid={`hint-phase-${surface()}`}
            class={
            props.hintPhase === "failed"
              ? "hint-phase-note hint-phase-err"
              : "hint-phase-note"
          }
          role="status"
        >
          {phaseNote()}
        </p>
      </Show>

      <div class="hint-body">
        <div class="hint-section">
          <h3 class="hint-section-label">[ANSWER]</h3>
          <Show
            when={props.answer.trim().length > 0}
            fallback={
              <p class="live-placeholder">
                {props.hintBusy || props.hintPhase === "running"
                  ? "Ожидание ответа модели…"
                  : surface() === "practice"
                    ? "Ответ появится после запроса fast-подсказки (режим практики, без live-транскрипта)."
                    : "Ответ появится после fast-подсказки или авто-подсказки."}
              </p>
            }
          >
            <pre class="hint-pre" data-testid={`hint-answer-${surface()}`}>{props.answer}</pre>
          </Show>
        </div>
        <div class="hint-section">
          <h3 class="hint-section-label">[ADVICE]</h3>
          <Show
            when={props.advice.trim().length > 0}
            fallback={
              <p class="live-placeholder">
                {props.hintBusy || props.hintPhase === "running"
                  ? "…"
                  : "Совет по подаче — одна короткая строка."}
              </p>
            }
          >
            <p class="hint-advice" data-testid={`hint-advice-${surface()}`}>{props.advice}</p>
          </Show>
        </div>
      </div>
      <Show
        when={props.onFastHint && props.onDeepThink}
        fallback={
          <p class="hint-actions-note">
            {surface() === "practice"
              ? "Укажите сессию и текст вопроса, затем запросите подсказку (нужен LiteLLM)."
              : "Запустите mock или Deepgram и дождитесь маркера вопроса — затем можно запросить подсказку (нужен LiteLLM)."}
          </p>
        }
      >
        <div class="hint-actions-row">
          <Show when={showFast()}>
            <button
              data-testid={`hint-fast-${surface()}`}
              type="button"
              class="btn-primary"
              disabled={!props.canRequestHint}
              onClick={() => props.onFastHint?.()}
            >
              Подсказка (fast)
            </button>
          </Show>
          <Show when={props.canRegenerate && props.onRegenerate}>
            <button
              data-testid={`hint-regenerate-${surface()}`}
              type="button"
              class="shell-btn-add"
              disabled={!props.canRequestHint || props.hintBusy}
              onClick={() => props.onRegenerate?.()}
            >
              Перегенерировать
            </button>
          </Show>
          <button
            data-testid={`hint-deep-${surface()}`}
            type="button"
            class="shell-btn-add"
            disabled={!props.canRequestHint || props.hintBusy}
            onClick={() => props.onDeepThink?.()}
          >
            Deep Think
          </button>
        </div>
        <p class="hint-actions-note">
          {surface() === "practice"
            ? "Поток транскрипта Live не используется. Профиль, домен и сессия задают тот же контекст, что и в live; ответ в формате [TYPE] / [ANSWER] / [ADVICE]."
            : "Провайдер, модель и оценка стоимости — внизу экрана. Текст уходит в выбранный вами LiteLLM; данные хранятся локально, ключи — в хранилище Windows."}
        </p>
      </Show>
    </section>
  );
}
