import { test, expect } from "@playwright/test";
import { gotoApp, openRail } from "./helpers";

test("shell navigation exposes all primary surfaces", async ({ page }) => {
  await gotoApp(page);

  await openRail(page, "rail-live", "Live");
  await openRail(page, "rail-knowledge", "База знаний");
  await openRail(page, "rail-practice", "Практика");
  await openRail(page, "rail-review", "Разбор сессии");
  await openRail(page, "rail-settings", "Настройки");

  await expect(page.getByText("данные локально")).toBeVisible();
  await expect(page.getByText("С чего начать")).toBeVisible();
});

