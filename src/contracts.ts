export type AppSettingsDto = {
  schemaVersion: number;
  litellmBaseUrl: string;
  defaultHintModel: string;
  defaultClassifierModel: string;
  primaryLanguage: string;
};

export type CredentialSlot = "deepgramApiKey" | "litellmApiKey";

export type UiError = {
  code: string;
  message: string;
};

export function errorMessage(e: unknown): string {
  if (e && typeof e === "object" && "message" in e) {
    const m = (e as { message?: unknown }).message;
    if (typeof m === "string" && m.length > 0) {
      return m;
    }
  }
  if (typeof e === "string") {
    try {
      const parsed = JSON.parse(e) as UiError;
      if (parsed?.message) {
        return parsed.message;
      }
    } catch {
      return e;
    }
  }
  return "Произошла ошибка. Повторите попытку.";
}
