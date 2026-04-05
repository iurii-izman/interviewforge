import { test, expect } from "@playwright/test";
import { gotoApp, openRail } from "./helpers";

test("settings rejects URL credentials and saves valid non-secret fields", async ({ page }) => {
  await gotoApp(page);
  await openRail(page, "rail-settings", "Настройки");

  await expect(page.getByTestId("settings-rc-checklist")).toBeVisible();

  await page.getByTestId("settings-litellm-base-url").fill("https://user:pass@example.com");
  await page.getByTestId("settings-save").click();
  await expect(page.getByRole("alert")).toContainText("URL не должен содержать логин и пароль");

  await page.getByTestId("settings-litellm-base-url").fill("http://127.0.0.1:4000");
  await page.getByTestId("settings-default-hint-model").fill("automation-fast");
  await page.getByTestId("settings-save").click();

  await expect(page.getByRole("status")).toContainText("Настройки сохранены");
});

