import { test, expect } from "@playwright/test";
import { gotoApp, openRail } from "./helpers";

test("live controls cover mock and deepgram button lifecycle in automation mode", async ({ page }) => {
  await gotoApp(page);
  await openRail(page, "rail-live", "Live");

  const startSession = page.getByTestId("live-start-session");
  const startMock = page.getByTestId("live-start-mock");
  const stopMock = page.getByTestId("live-stop-mock");
  const startDeepgram = page.getByTestId("live-start-deepgram");
  const stopDeepgram = page.getByTestId("live-stop-deepgram");
  const pauseSession = page.getByTestId("live-pause-session");
  const resumeSession = page.getByTestId("live-resume-session");
  const endSession = page.getByTestId("live-end-session");

  await expect(startSession).toBeEnabled();

  await page.getByTestId("live-inspect-toggle").check();
  await expect(page.getByTestId("live-inspect-panel")).toBeVisible();
  await expect(page.getByTestId("live-inspect-automation-badge")).toBeVisible();
  await page.getByTestId("live-inspect-toggle").uncheck();

  await expect(startMock).toBeEnabled();
  await expect(stopMock).toBeDisabled();
  await expect(startDeepgram).toBeEnabled();
  await expect(stopDeepgram).toBeDisabled();

  await expect(page.getByTestId("live-stt-badge-mock")).toContainText("ожидание");
  await expect(page.getByTestId("live-stt-badge-deepgram")).toContainText("ожидание");

  await startDeepgram.click();
  await expect(page.getByTestId("live-stt-badge-deepgram")).toContainText("активен");
  await expect(page.getByText("Deepgram STT активен")).toBeVisible();
  await expect(startDeepgram).toBeDisabled();
  await expect(stopDeepgram).toBeEnabled();
  await expect(pauseSession).toBeEnabled();

  await stopDeepgram.click();
  await expect(page.getByText("Deepgram STT активен")).toHaveCount(0);
  await expect(stopDeepgram).toBeDisabled();
  await expect(startDeepgram).toBeEnabled();

  await startMock.click();
  await expect(page.getByTestId("live-stt-badge-mock")).toContainText("активен");
  await expect(page.getByText("Mock STT выполняется")).toBeVisible();
  await expect(stopMock).toBeEnabled();

  await pauseSession.click();
  await expect(page.getByTestId("live-mock-exit-user")).toBeVisible();
  await expect(resumeSession).toBeVisible();
  await expect(resumeSession).toBeEnabled();

  await resumeSession.click();
  await expect(page.getByText("Mock STT выполняется")).toBeVisible();

  await endSession.click();
  await expect(page.getByTestId("live-status-pill")).toContainText("Сессия не запущена");
  await expect(stopMock).toBeDisabled();
  await expect(stopDeepgram).toBeDisabled();
  await expect(startMock).toBeEnabled();
  await expect(startDeepgram).toBeEnabled();
});
