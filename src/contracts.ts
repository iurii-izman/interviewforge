export type AppSettingsDto = {
  schemaVersion: number;
  litellmBaseUrl: string;
  defaultHintModel: string;
  defaultClassifierModel: string;
  defaultDeepThinkModel: string;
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
  /** When omitted, backend uses `default`. */
  retentionMode?: string;
};

/** Review / export (Milestone 14) — mirrors `ipc_data` + `review_commands`. */
export type TranscriptChunkReviewDto = {
  id: string;
  speaker: string;
  text: string;
  startSec: number;
  endSec: number;
  isPartial: boolean;
  createdAt: string;
};

export type AiResponseReviewDto = {
  id: string;
  detectedQuestionId: string;
  provider: string;
  model: string;
  answerText: string;
  adviceText: string;
  isDeepThink: boolean;
  promptTokens: number;
  completionTokens: number;
  estimatedCostUsd: number;
  createdAt: string;
};

export type DetectedQuestionReviewDto = {
  id: string;
  transcriptChunkId: string;
  normalizedText: string;
  questionType: string;
  confidence: number;
  detectionStage: string;
  createdAt: string;
  responses: AiResponseReviewDto[];
};

export type CostEventReviewDto = {
  id: string;
  provider: string;
  model: string;
  eventType: string;
  amountUsd: number;
  createdAt: string;
};

export type ReviewNamedCountDto = {
  key: string;
  count: number;
};

export type ReviewCostByEventTypeDto = {
  eventType: string;
  totalUsd: number;
  eventCount: number;
};

export type ReviewSessionTimelineDto = {
  firstTranscriptChunkAt: string | null;
  lastTranscriptChunkAt: string | null;
  firstDetectedQuestionAt: string | null;
  lastDetectedQuestionAt: string | null;
  firstCostEventAt: string | null;
  lastCostEventAt: string | null;
};

/** Local aggregates from SQLite rows; no scoring. Mirror `review_analytics.rs`. */
export type ReviewSessionAnalyticsDto = {
  transcriptChunkCount: number;
  transcriptFinalChunkCount: number;
  transcriptPartialChunkCount: number;
  transcriptTotalChars: number;
  transcriptTimelineSpanSec: number | null;
  transcriptDistinctSpeakers: number;
  detectedQuestionCount: number;
  questionsWithAnySavedResponse: number;
  questionsWithFastHintResponse: number;
  questionsWithDeepThinkResponse: number;
  questionsWithoutSavedResponse: number;
  aiResponseTotalCount: number;
  aiResponseFastCount: number;
  aiResponseDeepThinkCount: number;
  hintCoverageRatio: number | null;
  questionTypeCounts: ReviewNamedCountDto[];
  detectionStageCounts: ReviewNamedCountDto[];
  costByEventType: ReviewCostByEventTypeDto[];
  detectionConfidenceAverage: number | null;
  timeline: ReviewSessionTimelineDto;
};

export type ReviewBundleDto = {
  session: SessionDto;
  profileName: string;
  domainName: string;
  transcript: TranscriptChunkReviewDto[];
  questions: DetectedQuestionReviewDto[];
  costEvents: CostEventReviewDto[];
  costTotalUsd: number;
  analytics: ReviewSessionAnalyticsDto;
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
  | {
      kind: "questionDetected";
      sessionId: string;
      chunkId: string;
      detectedQuestionId: string;
      normalizedText: string;
      confidence: number;
      detectionStage: string;
      questionType: string;
    }
  | { kind: "cleared"; sessionId: string };

export type HintStreamEvent =
  | {
      kind: "hintRunStarted";
      sessionId: string;
      hintId: string;
      isDeepThink: boolean;
    }
  /** `code`: LITELLM_* from backend (credentials, rate limit, timeout, circuit, etc.). */
  | { kind: "hintFailed"; sessionId: string; hintId: string; code: string }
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

/** Mirrors `mock_transcript::MOCK_ENGINE_IDLE_DETAIL` — mock engine finished or cancelled. */
export const MOCK_ENGINE_IDLE_DETAIL = "mock_engine_idle";

/** Mirrors `mock_transcript::MOCK_SCRIPT_FINISHED_DETAIL` — scripted mock run reached normal end. */
export const MOCK_SCRIPT_FINISHED_DETAIL = "mock_script_finished";

/** Mirrors `mock_transcript::MOCK_USER_STOPPED_DETAIL` — cooperative stop (user / pause / cancel). */
export const MOCK_USER_STOPPED_DETAIL = "mock_user_stopped";

/** Mirrors `mock_transcript::MOCK_SCRIPT_ERROR_DETAIL` — DB/IPC error during scripted run. */
export const MOCK_SCRIPT_ERROR_DETAIL = "mock_script_error";

/** Mirrors `deepgram_stt::DEEPGRAM_SESSION_IDLE_DETAIL` — Deepgram worker exited (stop, cancel, or reconnect exhausted). */
export const DEEPGRAM_SESSION_IDLE_DETAIL = "deepgram_session_idle";

export type CredentialSlot = "deepgramApiKey" | "litellmApiKey";

export type UiError = {
  code: string;
  message: string;
};

/** Parsed live hint text (see docs/prompt-output-contract.md). */
export type HintParseIssueDto = {
  code: string;
  message: string;
};

export type ParsedHintOutputDto = {
  typeLabel: string | null;
  answer: string;
  advice: string;
  issues: HintParseIssueDto[];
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
