import { test, expect } from "@playwright/test";
import { gotoApp, openRail } from "./helpers";

test("practice flow supports typed question, fast, regenerate, deep think and parser preview", async ({ page }) => {
  await gotoApp(page);
  await openRail(page, "rail-practice", "Практика");

  await expect(page.getByTestId("practice-create-draft")).toBeEnabled();
  await page.getByTestId("practice-create-draft").click();
  await page.getByTestId("practice-question-input").fill("Расскажите о случае, когда вы вели сложную миграцию.");
  await expect(page.getByTestId("practice-register-question")).toBeEnabled();
  await page.getByTestId("practice-register-question").click();
  await page.getByTestId("hint-fast-practice").click();

  await expect(page.getByTestId("hint-answer-practice")).toContainText("Кратко обозначь контекст");
  await expect(page.getByTestId("hint-advice-practice")).toContainText("Держи ответ коротким");

  await page.getByTestId("hint-regenerate-practice").click();
  await expect(page.getByTestId("hint-phase-practice")).toContainText("Подсказка готова");

  await page.getByTestId("hint-deep-practice").click();
  await expect(page.getByTestId("hint-answer-practice")).toContainText("архитектурный контекст");

  await page.getByTestId("practice-insert-sample").click();
  await page.getByTestId("practice-parse-output").click();
  await expect(page.getByRole("heading", { name: "[TYPE]" })).toBeVisible();
});
