/**
 * Automation lane: tests run against Vite with AUTOMATION_MODE=1 (mock Tauri / mock backend).
 * Not a substitute for `pnpm tauri dev` runtime proof — see docs/verification-lanes.md.
 */
import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "./tests/acceptance",
  fullyParallel: true,
  retries: process.env.CI ? 2 : 0,
  use: {
    baseURL: "http://127.0.0.1:1420",
    trace: "retain-on-failure",
  },
  webServer: {
    command: "pnpm run dev:automation",
    url: "http://127.0.0.1:1420",
    reuseExistingServer: !process.env.CI,
    env: {
      ...process.env,
      AUTOMATION_MODE: "1",
    },
  },
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"] },
    },
  ],
});

