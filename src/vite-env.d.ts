/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_SENTRY_DSN?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}

declare const __APP_VERSION__: string;
declare const __AUTOMATION_MODE__: boolean;

declare module "*?raw" {
  const content: string;
  export default content;
}
