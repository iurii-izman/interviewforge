import * as Sentry from "@sentry/browser";

let initialized = false;

function nonEmpty(value: string | undefined): string | null {
  const trimmed = value?.trim();
  return trimmed ? trimmed : null;
}

export function initFrontendSentry(): void {
  if (initialized) {
    return;
  }

  const dsn = nonEmpty(import.meta.env.VITE_SENTRY_DSN);
  if (!dsn) {
    return;
  }

  Sentry.init({
    dsn,
    environment: import.meta.env.DEV ? "development" : "production",
    release: __APP_VERSION__,
    sendDefaultPii: false,
  });

  Sentry.setTag("app.layer", "frontend");
  Sentry.setTag("runtime.layer", "browser");

  initialized = true;
}

