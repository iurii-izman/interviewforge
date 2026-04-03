export type AppSettingsDto = {
  schemaVersion: number;
  litellmBaseUrl: string;
  defaultHintModel: string;
  defaultClassifierModel: string;
  primaryLanguage: string;
};

/** Mirrors `ipc_data` / SQLite profile row (camelCase on the wire). */
export type ProfileDto = {
  id: string;
  name: string;
  resumeSummary: string;
  targetRole: string;
  targetCompany: string;
  primaryLanguage: string;
  createdAt: string;
  updatedAt: string;
};

export type NewProfileDto = {
  name: string;
  resumeSummary: string;
  targetRole: string;
  targetCompany: string;
  primaryLanguage: string;
};

export type StoryCardDto = {
  id: string;
  profileId: string;
  title: string;
  situation: string;
  task: string;
  action: string;
  result: string;
  tags: string;
  importance: number;
  updatedAt: string;
};

export type NewStoryCardDto = {
  profileId: string;
  title: string;
  situation: string;
  task: string;
  action: string;
  result: string;
  tags: string;
  importance: number;
};

export type CheatsheetDto = {
  id: string;
  profileId: string;
  title: string;
  markdownPath: string;
  updatedAt: string;
};

export type NewCheatsheetDto = {
  profileId: string;
  title: string;
  markdownPath: string;
};

export type DomainProfileDto = {
  id: string;
  name: string;
  promptPath: string;
  description: string;
  isBuiltin: boolean;
};

export type NewDomainProfileDto = {
  name: string;
  promptPath: string;
  description: string;
};

export type SessionDto = {
  id: string;
  profileId: string;
  domainProfileId: string;
  status: string;
  retentionMode: string;
  startedAt: string;
  endedAt: string | null;
  notes: string;
  tags: string;
};

export type CreateSessionDraftDto = {
  profileId: string;
  domainProfileId: string;
};

/** Mirrors `stream_events.rs` — internally tagged by `kind` (camelCase). */
export type TranscriptStreamEvent =
  | {
      kind: "partialChunk";
      sessionId: string;
      chunkId: string;
      speaker: string;
      text: string;
      startSec: number;
      endSec: number;
    }
  | {
      kind: "finalChunk";
      sessionId: string;
      chunkId: string;
      speaker: string;
      text: string;
      startSec: number;
      endSec: number;
    }
  | { kind: "cleared"; sessionId: string };

export type HintStreamEvent =
  | { kind: "answerDelta"; sessionId: string; hintId: string; delta: string }
  | { kind: "adviceDelta"; sessionId: string; hintId: string; delta: string }
  | { kind: "segmentComplete"; sessionId: string; hintId: string; segment: string }
  | { kind: "hintComplete"; sessionId: string; hintId: string };

export type CostStreamEvent =
  | { kind: "sessionTotal"; sessionId: string; totalUsd: number; currency: string }
  | {
      kind: "lineItem";
      sessionId: string;
      amountUsd: number;
      eventType: string;
      provider: string;
      model: string;
    };

export type StatusStreamEvent = {
  kind: "phase";
  phase: string;
  detail: string | null;
  provider: string | null;
  model: string | null;
};

export type CredentialSlot = "deepgramApiKey" | "litellmApiKey";

export type UiError = {
  code: string;
  message: string;
};

export function errorMessage(e: unknown): string {
  if (e && typeof e === "object" && "message" in e) {
    const m = (e as { message?: unknown }).message;
    if (typeof m === "string" && m.length > 0) {
      return m;
    }
  }
  if (typeof e === "string") {
    try {
      const parsed = JSON.parse(e) as UiError;
      if (parsed?.message) {
        return parsed.message;
      }
    } catch {
      return e;
    }
  }
  return "Произошла ошибка. Повторите попытку.";
}
