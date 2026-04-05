import { createSignal, onMount, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type { AppSettingsDto, CredentialSlot } from "./contracts";
import { errorMessage } from "./contracts";

export default function SettingsForm() {
  const [loading, setLoading] = createSignal(true);
  const [saving, setSaving] = createSignal(false);
  const [banner, setBanner] = createSignal<string | null>(null);
  const [error, setError] = createSignal<string | null>(null);

  const [litellmBaseUrl, setLitellmBaseUrl] = createSignal("");
  const [defaultHintModel, setDefaultHintModel] = createSignal("");
  const [defaultClassifierModel, setDefaultClassifierModel] = createSignal("");
  const [defaultDeepThinkModel, setDefaultDeepThinkModel] = createSignal("");
  const [primaryLanguage, setPrimaryLanguage] = createSignal<"ru" | "en">("ru");
  const [schemaVersion, setSchemaVersion] = createSignal(1);

  const [deepgramPresent, setDeepgramPresent] = createSignal(false);
  const [litellmKeyPresent, setLitellmKeyPresent] = createSignal(false);
  const [deepgramDraft, setDeepgramDraft] = createSignal("");
  const [litellmKeyDraft, setLitellmKeyDraft] = createSignal("");

  async function refreshPresence() {
    const dg = await invoke<boolean>("credential_present", {
      slot: "deepgramApiKey" satisfies CredentialSlot,
    });
    const ll = await invoke<boolean>("credential_present", {
      slot: "litellmApiKey" satisfies CredentialSlot,
    });
    setDeepgramPresent(dg);
    setLitellmKeyPresent(ll);
  }

  onMount(async () => {
    setLoading(true);
    setError(null);
    try {
      const s = await invoke<AppSettingsDto>("load_app_settings");
      setSchemaVersion(s.schemaVersion);
      setLitellmBaseUrl(s.litellmBaseUrl);
      setDefaultHintModel(s.defaultHintModel);
      setDefaultClassifierModel(s.defaultClassifierModel);
      setDefaultDeepThinkModel(s.defaultDeepThinkModel);
      setPrimaryLanguage(s.primaryLanguage === "en" ? "en" : "ru");
      await refreshPresence();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setLoading(false);
    }
  });

  function dto(): AppSettingsDto {
    return {
      schemaVersion: schemaVersion(),
      litellmBaseUrl: litellmBaseUrl(),
      defaultHintModel: defaultHintModel(),
      defaultClassifierModel: defaultClassifierModel(),
      defaultDeepThinkModel: defaultDeepThinkModel(),
      primaryLanguage: primaryLanguage(),
    };
  }

  async function onSave(e: Event) {
    e.preventDefault();
    setSaving(true);
    setBanner(null);
    setError(null);
    try {
      await invoke("save_app_settings", { dto: dto() });
      const dg = deepgramDraft().trim();
      const lk = litellmKeyDraft().trim();
      if (dg.length > 0) {
        await invoke("save_credential", {
          slot: "deepgramApiKey" satisfies CredentialSlot,
          value: dg,
        });
        setDeepgramDraft("");
      }
      if (lk.length > 0) {
        await invoke("save_credential", {
          slot: "litellmApiKey" satisfies CredentialSlot,
          value: lk,
        });
        setLitellmKeyDraft("");
      }
      await refreshPresence();
      setBanner("Настройки сохранены.");
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setSaving(false);
    }
  }

  async function onClear(slot: CredentialSlot) {
    setError(null);
    setBanner(null);
    try {
      await invoke("delete_credential", { slot });
      if (slot === "deepgramApiKey") {
        setDeepgramDraft("");
      } else {
        setLitellmKeyDraft("");
      }
      await refreshPresence();
      setBanner("Ключ удалён из хранилища ОС.");
    } catch (err) {
      setError(errorMessage(err));
    }
  }

  return (
    <section class="settings settings-in-shell">
      <h2 class="settings-heading">Настройки</h2>
      <p class="settings-privacy">
        Несекретные параметры — в файле профиля приложения. Ключи API хранятся в
        хранилище учётных данных Windows, не в SQLite и не в логах. Подсказки помогают структурировать мысли; формулировать
        ответ по-прежнему нужно вам.
      </p>

      <div class="settings-rc-checklist" data-testid="settings-rc-checklist" role="region" aria-label="Перед первым запуском">
        <p class="settings-rc-checklist-title">Перед первым запуском Live / Практики</p>
        <ol class="settings-rc-checklist-list">
          <li>
            <strong>LiteLLM</strong> — укажите рабочий base URL (шлюз должен быть доступен с этой машины).
          </li>
          <li>
            <strong>Ключ LiteLLM</strong> — сохраните, если шлюз требует авторизацию.
          </li>
          <li>
            <strong>Ключ Deepgram</strong> — нужен для live STT; для демо достаточно <strong>Mock STT</strong> на экране Live.
          </li>
        </ol>
      </div>

      <Show when={loading()}>
        <p class="settings-muted">Загрузка…</p>
      </Show>

      <Show when={!loading()}>
        <form class="settings-form" onSubmit={onSave}>
          <label class="field">
            <span class="field-label">LiteLLM base URL</span>
            <input
              data-testid="settings-litellm-base-url"
              class="field-input"
              type="url"
              value={litellmBaseUrl()}
              onInput={(ev) => setLitellmBaseUrl(ev.currentTarget.value)}
              autocomplete="off"
            />
          </label>

          <label class="field">
            <span class="field-label">Модель подсказок (по умолчанию)</span>
            <input
              data-testid="settings-default-hint-model"
              class="field-input"
              type="text"
              value={defaultHintModel()}
              onInput={(ev) => setDefaultHintModel(ev.currentTarget.value)}
              placeholder="например claude-haiku-4-5-20251001"
              autocomplete="off"
            />
          </label>

          <label class="field">
            <span class="field-label">Модель классификатора (по умолчанию)</span>
            <input
              data-testid="settings-default-classifier-model"
              class="field-input"
              type="text"
              value={defaultClassifierModel()}
              onInput={(ev) => setDefaultClassifierModel(ev.currentTarget.value)}
              autocomplete="off"
            />
          </label>

          <label class="field">
            <span class="field-label">Модель Deep Think (по умолчанию)</span>
            <input
              data-testid="settings-default-deepthink-model"
              class="field-input"
              type="text"
              value={defaultDeepThinkModel()}
              onInput={(ev) => setDefaultDeepThinkModel(ev.currentTarget.value)}
              placeholder="например claude-sonnet-4-6-20250514"
              autocomplete="off"
            />
          </label>

          <label class="field">
            <span class="field-label">Основной язык</span>
            <select
              data-testid="settings-primary-language"
              class="field-input"
              value={primaryLanguage()}
              onChange={(ev) =>
                setPrimaryLanguage(ev.currentTarget.value as "ru" | "en")
              }
            >
              <option value="ru">Русский</option>
              <option value="en">English</option>
            </select>
          </label>

          <fieldset class="secrets">
            <legend class="secrets-legend">Ключи API</legend>
            <p class="settings-muted">
              Значения не отображаются после сохранения. Оставьте поле пустым,
              чтобы не менять ключ.
            </p>

            <label class="field">
              <span class="field-label">
                Deepgram API key{" "}
                <Show when={deepgramPresent()}>
                  <span class="badge">сохранён</span>
                </Show>
              </span>
              <input
                data-testid="settings-deepgram-key"
                class="field-input"
                type="password"
                value={deepgramDraft()}
                onInput={(ev) => setDeepgramDraft(ev.currentTarget.value)}
                autocomplete="off"
              />
              <button
                data-testid="settings-clear-deepgram-key"
                type="button"
                class="btn-secondary"
                onClick={() => onClear("deepgramApiKey")}
              >
                Удалить ключ
              </button>
            </label>

            <label class="field">
              <span class="field-label">
                LiteLLM API key (если нужен){" "}
                <Show when={litellmKeyPresent()}>
                  <span class="badge">сохранён</span>
                </Show>
              </span>
              <input
                data-testid="settings-litellm-key"
                class="field-input"
                type="password"
                value={litellmKeyDraft()}
                onInput={(ev) => setLitellmKeyDraft(ev.currentTarget.value)}
                autocomplete="off"
              />
              <button
                data-testid="settings-clear-litellm-key"
                type="button"
                class="btn-secondary"
                onClick={() => onClear("litellmApiKey")}
              >
                Удалить ключ
              </button>
            </label>
          </fieldset>

          <Show when={banner()}>
            <p class="banner banner-ok" role="status">
              {banner()}
            </p>
          </Show>
          <Show when={error()}>
            <p class="banner banner-err" role="alert">
              {error()}
            </p>
          </Show>

          <button data-testid="settings-save" class="btn-primary" type="submit" disabled={saving()}>
            <span data-testid="settings-save-label">{saving() ? "Сохранение…" : "Сохранить"}</span>
          </button>
        </form>
      </Show>
    </section>
  );
}
