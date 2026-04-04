import { test, expect } from "@playwright/test";
import { gotoApp, openRail } from "./helpers";

test("knowledge flow supports basic profile, story, cheatsheet and draft creation", async ({ page }) => {
  await gotoApp(page);
  await openRail(page, "rail-knowledge", "База знаний");

  await page.getByTestId("knowledge-create-profile").click();
  await page.getByTestId("knowledge-profile-name").fill("QA Profile");
  await page.getByTestId("knowledge-save-profile").click();
  await expect(page.getByRole("status")).toContainText("Профиль сохранён");

  await page.getByTestId("knowledge-create-story").click();
  await page.getByTestId("knowledge-story-title").fill("QA Story");
  await page.getByTestId("knowledge-save-story").click();
  await expect(page.getByRole("status")).toContainText("Карточка сохранена");

  await page.getByTestId("knowledge-create-sheet").click();
  await page.getByTestId("knowledge-sheet-title").fill("QA Sheet");
  await page.getByTestId("knowledge-save-sheet").click();
  await expect(page.getByRole("status")).toContainText("Шпаргалка сохранена");

  await page.getByTestId("knowledge-create-draft").click();
  await expect(page.getByRole("status")).toContainText("Черновик сессии создан");
});

