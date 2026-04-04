/** DG-02: explicit mock / Deepgram lifecycle labels for Live (no transport logic). */
/** MK-03: mock thread exit reason is separate (`mock_user_stopped` / `mock_script_error` / `mock_script_finished` on the wire). */

export type SttEngineId = "mock" | "deepgram";

export type SttEnginePhase =
  | "idle"
  | "starting"
  | "active"
  | "stopping"
  | "failed"
  /** Mock only: scripted run finished successfully (not an error). */
  | "completed";

export type SttPendingOp = { engine: SttEngineId; kind: "start" | "stop" } | null;

export function computeMockPhase(
  mockRunning: boolean,
  busy: boolean,
  pending: SttPendingOp,
  failedDetail: string | null,
  scriptFinished: boolean,
): SttEnginePhase {
  if (pending?.engine === "mock" && pending.kind === "start" && busy) {
    return "starting";
  }
  if (pending?.engine === "mock" && pending.kind === "stop" && busy) {
    return "stopping";
  }
  if (mockRunning) {
    return "active";
  }
  if (failedDetail?.trim()) {
    return "failed";
  }
  if (scriptFinished) {
    return "completed";
  }
  return "idle";
}

export function computeDeepgramPhase(
  deepgramRunning: boolean,
  busy: boolean,
  pending: SttPendingOp,
  failedDetail: string | null,
): SttEnginePhase {
  if (pending?.engine === "deepgram" && pending.kind === "start" && busy) {
    return "starting";
  }
  if (pending?.engine === "deepgram" && pending.kind === "stop" && busy) {
    return "stopping";
  }
  if (deepgramRunning) {
    return "active";
  }
  if (failedDetail?.trim()) {
    return "failed";
  }
  return "idle";
}

/** CSS modifier for `live-stt-badge` by phase. */
export function sttBadgeClass(phase: SttEnginePhase): string {
  return `live-stt-badge live-stt-badge--${phase}`;
}

/** Short badge text (Mock · … / Deepgram · …). */
export function phaseBadgeShort(phase: SttEnginePhase): string {
  switch (phase) {
    case "idle":
      return "ожидание";
    case "starting":
      return "запуск…";
    case "active":
      return "активен";
    case "stopping":
      return "остановка…";
    case "failed":
      return "ошибка";
    case "completed":
      return "сценарий готов";
    default:
      return "—";
  }
}
