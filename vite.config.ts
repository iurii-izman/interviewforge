import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import solid from "vite-plugin-solid";

const host = process.env.TAURI_DEV_HOST;
const __dirname = path.dirname(fileURLToPath(import.meta.url));
/** When "1", Playwright/automation uses mock @tauri-apps/api shims (src/testkit); no real Rust IPC. */
const automationMode = process.env.AUTOMATION_MODE === "1";

export default defineConfig(() => ({
  plugins: [solid()],
  define: {
    __APP_VERSION__: JSON.stringify(process.env.npm_package_version ?? "0.0.0"),
    __AUTOMATION_MODE__: JSON.stringify(automationMode),
  },
  resolve: {
    alias: {
      "@fixtures": path.resolve(__dirname, "fixtures"),
      ...(automationMode
        ? {
            "@tauri-apps/api/core": path.resolve(__dirname, "src/testkit/mockTauriCore.ts"),
            "@tauri-apps/api/window": path.resolve(__dirname, "src/testkit/mockTauriWindow.ts"),
          }
        : {}),
    },
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
