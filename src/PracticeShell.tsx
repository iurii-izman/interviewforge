import { createSignal, For, onMount, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { errorMessage } from "./contracts";
import {
  HINT_OUTPUT_CONTRACT_SAMPLE,
  parseHintOutput,
  type ParsedHintOutput,
} from "./hintOutputParse";

export default function PracticeShell() {
  const [question, setQuestion] = createSignal("");
  const [submitted, setSubmitted] = createSignal(false);

  const [promptNames, setPromptNames] = createSignal<string[]>([]);
  const [selectedPrompt, setSelectedPrompt] = createSignal("");
  const [promptBody, setPromptBody] = createSignal<string | null>(null);
  const [promptError, setPromptError] = createSignal<string | null>(null);
  const [promptLoading, setPromptLoading] = createSignal(false);

  const [rawModelOutput, setRawModelOutput] = createSignal("");
  const [parsed, setParsed] = createSignal<ParsedHintOutput | null>(null);

  onMount(async () => {
    try {
      const list = await invoke<string[]>("list_prompt_files");
      setPromptNames(list);
      const hint = list.find((n) => n === "hint.md");
      const first = hint ?? list[0];
      if (first) {
        setSelectedPrompt(first);
        await loadPrompt(first);
      }
    } catch (e) {
      setPromptError(errorMessage(e));
    }
  });

  async function loadPrompt(name: string) {
    if (!name) {
      setPromptBody(null);
      return;
    }
    setPromptLoading(true);
    setPromptError(null);
    try {
      const text = await invoke<string>("read_prompt_file", { name });
      setPromptBody(text);
    } catch (e) {
      setPromptBody(null);
      setPromptError(errorMessage(e));
    } finally {
      setPromptLoading(false);
    }
  }

  function onSubmit(e: Event) {
    e.preventDefault();
    if (!question().trim()) {
      return;
    }
    setSubmitted(true);
  }

  function onInsertSample() {
    setRawModelOutput(HINT_OUTPUT_CONTRACT_SAMPLE);
    setParsed(null);
  }

  function onParse() {
    setParsed(parseHintOutput(rawModelOutput()));
  }

  return (
    <section class="shell shell-practice">
      <h2 class="shell-heading">Практика</h2>
      <p class="shell-lead">
        Режим без аудио: позже здесь будет запрос к LiteLLM по `practice.md`. Сейчас — загрузка markdown-промптов из
        `prompts/` и проверка разбора ответа в формате [TYPE] / [ANSWER] / [ADVICE].
      </p>

      <div class="practice-block">
        <h3 class="shell-sub">Файлы промптов</h3>
        <p class="settings-muted">
          Чтение только разрешённых имён; каталог задаётся dev-сборкой или ресурсами Tauri (`docs/prompts-ipc.md`).
        </p>
        <Show when={promptError()}>
          <p class="banner banner-err" role="alert">
            {promptError()}
          </p>
        </Show>
        <div class="practice-row">
          <label class="field practice-field-inline">
            <span class="field-label">Файл</span>
            <select
              class="field-input"
              value={selectedPrompt()}
              disabled={promptNames().length === 0}
              onChange={async (ev) => {
                const v = ev.currentTarget.value;
                setSelectedPrompt(v);
                await loadPrompt(v);
              }}
            >
              <For each={promptNames()}>
                {(n) => <option value={n}>{n}</option>}
              </For>
            </select>
          </label>
          <Show when={promptLoading()}>
            <span class="settings-muted">Загрузка…</span>
          </Show>
        </div>
        <Show when={promptBody() !== null}>
          <pre class="practice-prompt-preview">{promptBody() ?? ""}</pre>
        </Show>
      </div>

      <form class="practice-form" onSubmit={onSubmit}>
        <label class="field">
          <span class="field-label">Ваш вопрос (как у интервьюера)</span>
          <textarea
            class="field-input shell-textarea"
            rows={3}
            value={question()}
            onInput={(ev) => setQuestion(ev.currentTarget.value)}
            placeholder="Например: Расскажите о случае, когда вы не успели в срок."
          />
        </label>
        <button type="submit" class="btn-primary">
          Отправить (заглушка, без сети)
        </button>
      </form>

      <Show when={submitted()}>
        <p class="settings-muted" role="status">
          Вопрос сохранён локально в форме; ответ модели на этой вехе не запрашивается.
        </p>
      </Show>

      <div class="practice-block">
        <h3 class="shell-sub">Проверка парсера вывода</h3>
        <p class="settings-muted">
          Вставьте сырой текст ответа модели или подставьте эталон из фикстуры `fixtures/expected/hint-parse/valid-full.txt`.
        </p>
        <div class="practice-row">
          <button type="button" class="shell-btn-add" onClick={onInsertSample}>
            Подставить пример контракта
          </button>
          <button type="button" class="btn-primary" onClick={onParse}>
            Разобрать
          </button>
        </div>
        <label class="field">
          <span class="field-label">Сырой вывод модели</span>
          <textarea
            class="field-input shell-textarea practice-raw"
            rows={10}
            value={rawModelOutput()}
            onInput={(ev) => setRawModelOutput(ev.currentTarget.value)}
          />
        </label>

        <Show when={parsed()}>
          {(p) => (
            <div class="practice-parse-result" role="region" aria-label="Результат разбора">
              <Show when={p().issues.length > 0}>
                <div class="parse-issues">
                  <span class="field-label">Замечания</span>
                  <ul class="parse-issue-list">
                    <For each={p().issues}>
                      {(it) => (
                        <li>
                          <code>{it.code}</code> — {it.message}
                        </li>
                      )}
                    </For>
                  </ul>
                </div>
              </Show>
              <div class="hint-section">
                <h4 class="hint-section-label">[TYPE]</h4>
                <p class="parse-value">{p().typeLabel ?? "—"}</p>
              </div>
              <div class="hint-section">
                <h4 class="hint-section-label">[ANSWER]</h4>
                <Show when={p().answer.trim().length > 0} fallback={<p class="live-placeholder">—</p>}>
                  <pre class="hint-pre">{p().answer}</pre>
                </Show>
              </div>
              <div class="hint-section">
                <h4 class="hint-section-label">[ADVICE]</h4>
                <Show when={p().advice.trim().length > 0} fallback={<p class="live-placeholder">—</p>}>
                  <p class="hint-advice">{p().advice}</p>
                </Show>
              </div>
            </div>
          )}
        </Show>
      </div>
    </section>
  );
}
