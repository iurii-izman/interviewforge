import type {
  CostStreamEvent,
  HintStreamEvent,
  StatusStreamEvent,
  TranscriptStreamEvent,
} from "./contracts";

export type TranscriptLine = {
  chunkId: string;
  speaker: string;
  text: string;
  isPartial: boolean;
  /** Set when backend emitted `questionDetected` for this chunk. */
  isDetectedQuestion?: boolean;
  /** Coarse type from detector (`questionDetected`), for hint badge. */
  questionType?: string;
};

export type HintBuffers = {
  hintId: string | null;
  answer: string;
  advice: string;
};

export type CostUiState = {
  totalUsd: number | null;
  currency: string;
  lastLineItems: { amountUsd: number; eventType: string; provider: string; model: string }[];
};

export type StatusUiState = {
  phase: string;
  detail: string | null;
  provider: string | null;
  model: string | null;
};

const MAX_LINE_ITEMS = 12;

export function initialHintBuffers(): HintBuffers {
  return { hintId: null, answer: "", advice: "" };
}

export function initialCostState(): CostUiState {
  return { totalUsd: null, currency: "USD", lastLineItems: [] };
}

export function initialStatusState(): StatusUiState {
  return {
    phase: "idle",
    detail: null,
    provider: null,
    model: null,
  };
}

export function applyTranscriptEvent(
  lines: TranscriptLine[],
  ev: TranscriptStreamEvent,
): TranscriptLine[] {
  if (ev.kind === "cleared") {
    return [];
  }
  if (ev.kind === "questionDetected") {
    return lines.map((l) =>
      l.chunkId === ev.chunkId
        ? { ...l, isDetectedQuestion: true, questionType: ev.questionType }
        : l,
    );
  }
  const isPartial = ev.kind === "partialChunk";
  const nextRow: TranscriptLine = {
    chunkId: ev.chunkId,
    speaker: ev.speaker,
    text: ev.text,
    isPartial,
  };
  const idx = lines.findIndex((l) => l.chunkId === ev.chunkId);
  if (idx >= 0) {
    const copy = [...lines];
    copy[idx] = nextRow;
    return copy;
  }
  return [...lines, nextRow];
}

export function applyHintEvent(prev: HintBuffers, ev: HintStreamEvent): HintBuffers {
  switch (ev.kind) {
    case "hintRunStarted":
      return {
        hintId: ev.hintId,
        answer: "",
        advice: "",
      };
    case "hintFailed":
      if (prev.hintId === ev.hintId) {
        return initialHintBuffers();
      }
      return prev;
    case "answerDelta":
      return {
        hintId: ev.hintId,
        answer: prev.hintId !== ev.hintId ? ev.delta : prev.answer + ev.delta,
        advice: prev.hintId !== ev.hintId ? "" : prev.advice,
      };
    case "adviceDelta":
      return {
        hintId: ev.hintId,
        answer: prev.hintId !== ev.hintId ? "" : prev.answer,
        advice: prev.hintId !== ev.hintId ? ev.delta : prev.advice + ev.delta,
      };
    case "segmentComplete":
      return prev;
    case "hintComplete":
      return prev;
    default:
      return prev;
  }
}

/** User-visible text for `hintFailed.code` from the LiteLLM reliability layer. */
export function formatHintFailureDetail(code: string): string {
  switch (code) {
    case "LITELLM_INVALID_CREDENTIALS":
      return "Ключ или URL LiteLLM отклонены (401/403). Проверьте настройки.";
    case "LITELLM_RATE_LIMITED":
      return "Лимит запросов LiteLLM (429). Подождите и повторите.";
    case "LITELLM_TIMEOUT":
      return "Тайм-аут LiteLLM. Проверьте сеть.";
    case "LITELLM_CIRCUIT_OPEN":
      return "LiteLLM временно заблокирован после ошибок. Подождите ~1 мин.";
    case "LITELLM_EMPTY_RESPONSE":
      return "Модель вернула пустой ответ.";
    case "LITELLM_BAD_RESPONSE":
      return "Некорректный ответ LiteLLM (JSON).";
    case "LITELLM_TRANSPORT":
    case "LITELLM_HTTP_ERROR":
    case "LITELLM_REQUEST_FAILED":
      return "Запрос к LiteLLM не выполнен (сеть, модель или ключ).";
    default:
      return code;
  }
}

export function applyCostEvent(prev: CostUiState, ev: CostStreamEvent): CostUiState {
  if (ev.kind === "sessionTotal") {
    return {
      ...prev,
      totalUsd: ev.totalUsd,
      currency: ev.currency || "USD",
    };
  }
  if (ev.kind === "lineItem") {
    const entry = {
      amountUsd: ev.amountUsd,
      eventType: ev.eventType,
      provider: ev.provider,
      model: ev.model,
    };
    const nextItems = [...prev.lastLineItems, entry];
    return {
      ...prev,
      lastLineItems:
        nextItems.length > MAX_LINE_ITEMS ? nextItems.slice(-MAX_LINE_ITEMS) : nextItems,
    };
  }
  return prev;
}

export function applyStatusEvent(_prev: StatusUiState, ev: StatusStreamEvent): StatusUiState {
  if (ev.kind === "phase") {
    return {
      phase: ev.phase,
      detail: ev.detail,
      provider: ev.provider,
      model: ev.model,
    };
  }
  return _prev;
}
