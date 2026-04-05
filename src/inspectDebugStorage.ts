const LIVE_INSPECT_KEY = "interviewforge.liveInspectOpen";

export function loadLiveInspectOpen(): boolean {
  try {
    return globalThis.localStorage?.getItem(LIVE_INSPECT_KEY) === "1";
  } catch {
    return false;
  }
}

export function saveLiveInspectOpen(open: boolean): void {
  try {
    globalThis.localStorage?.setItem(LIVE_INSPECT_KEY, open ? "1" : "0");
  } catch {
    /* ignore */
  }
}
