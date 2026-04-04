import { test, expect } from "@playwright/test";
import { gotoApp, openRail } from "./helpers";

test("live mock flow emits transcript, detected question and auto hint", async ({ page }) => {
  await gotoApp(page);
  await openRail(page, "rail-live", "Live");

  await page.getByTestId("live-start-session").click();
  await page.getByTestId("live-start-mock").click();

  await expect(page.getByTestId("live-transcript-log")).toContainText("Расскажите о проекте миграции");
  await expect(page.getByTestId("live-transcript-question")).toBeVisible();
  await expect(page.getByTestId("hint-answer-live")).toContainText("Кратко обозначь контекст");
  await expect(page.getByTestId("live-provider-line")).toContainText("litellm");
  await expect(page.getByTestId("live-cost-line")).toContainText("USD");
});

