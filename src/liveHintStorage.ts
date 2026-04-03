const AUTO_HINT_KEY = "interviewforge.live.autoHintAfterQuestion";

export function loadAutoHintPreference(): boolean {
  try {
    const v = localStorage.getItem(AUTO_HINT_KEY);
    if (v === null) {
      return true;
    }
    return v === "1" || v === "true";
  } catch {
    return true;
  }
}

export function saveAutoHintPreference(enabled: boolean): void {
  try {
    localStorage.setItem(AUTO_HINT_KEY, enabled ? "1" : "0");
  } catch {
    /* ignore */
  }
}
