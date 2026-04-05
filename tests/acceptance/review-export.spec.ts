import { test, expect } from "@playwright/test";
import { gotoApp, openRail } from "./helpers";

test("review flow shows bundle, saves notes and exports markdown", async ({ page }) => {
  await gotoApp(page);
  await openRail(page, "rail-review", "Разбор сессии");

  await expect(page.getByRole("listitem").filter({ hasText: "Automation Profile" })).toBeVisible();
  await page.getByTestId("review-notes-input").fill("Acceptance review note");
  await page.getByTestId("review-tags-input").fill("acceptance,automation");
  await page.getByTestId("review-save-notes").click();
  await expect(page.getByRole("status")).toContainText("сохранены");
  await expect(page.getByTestId("review-cost-table")).toBeVisible();
  await expect(page.getByTestId("review-session-analytics")).toBeVisible();
  await expect(page.getByTestId("review-analytics-cost-by-type")).toBeVisible();

  const downloadPromise = page.waitForEvent("download");
  await page.getByTestId("review-export-markdown").click();
  const download = await downloadPromise;
  expect(download.suggestedFilename()).toContain("interviewforge-session-");
});
