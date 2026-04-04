/** Local persistence for Milestone 15 session / window controls (not secrets). */

const KEY_ALWAYS_ON_TOP = "interviewforge.alwaysOnTop";
const KEY_LAST_STT = "interviewforge.lastSttEngine";

export type LastSttEngine = "mock" | "deepgram";

export function loadAlwaysOnTop(): boolean {
  try {
    return localStorage.getItem(KEY_ALWAYS_ON_TOP) === "1";
  } catch {
    return false;
  }
}

export function saveAlwaysOnTop(value: boolean): void {
  try {
    localStorage.setItem(KEY_ALWAYS_ON_TOP, value ? "1" : "0");
  } catch {
    /* ignore */
  }
}

export function loadLastSttEngine(): LastSttEngine | null {
  try {
    const v = localStorage.getItem(KEY_LAST_STT);
    if (v === "mock" || v === "deepgram") {
      return v;
    }
    return null;
  } catch {
    return null;
  }
}

export function saveLastSttEngine(engine: LastSttEngine): void {
  try {
    localStorage.setItem(KEY_LAST_STT, engine);
  } catch {
    /* ignore */
  }
}

/** Skip app shortcuts while typing in form controls. */
export function keyboardEventTargetIsEditable(ev: KeyboardEvent): boolean {
  const t = ev.target;
  if (!t || !(t instanceof HTMLElement)) {
    return false;
  }
  const tag = t.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") {
    return true;
  }
  if (t.isContentEditable) {
    return true;
  }
  return false;
}
