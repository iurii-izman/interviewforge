import { test, expect } from "@playwright/test";
import { gotoApp, openRail } from "./helpers";

test("browser-safe hotkeys toggle UI flows in automation mode", async ({ page }) => {
  await gotoApp(page);

  await expect(page.getByTestId("always-on-top-toggle")).not.toBeChecked();
  await page.keyboard.press("Control+Shift+H");
  await expect(page.getByTestId("always-on-top-toggle")).toBeChecked();

  await openRail(page, "rail-live", "Live");
  await page.getByTestId("live-start-session").click();
  await page.getByTestId("live-start-mock").click();
  await expect(page.getByText("Mock STT выполняется")).toBeVisible();
  await page.keyboard.press("Control+Shift+S");
  await expect(page.getByTestId("live-resume-session")).toBeVisible();
  await page.keyboard.press("Control+Shift+S");
  await expect(page.getByText("Mock STT выполняется")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("live-status-pill")).toContainText("Сессия не запущена");
});
