/**
 * Playwright helpers for the automation lane (mock-backed Tauri via AUTOMATION_MODE).
 * @see docs/verification-lanes.md
 */
import { expect, type Page } from "@playwright/test";

export async function gotoApp(page: Page) {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-automation-mode", "1");
}

export async function openRail(page: Page, testId: string, heading: string) {
  await page.getByTestId(testId).click();
  await expect(page.getByRole("heading", { level: 2, name: heading })).toBeVisible();
}

