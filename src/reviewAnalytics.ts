/**
 * Testkit mirror of `src-tauri/src/review_analytics.rs` (R02).
 * If you change aggregation rules, update both files.
 */
import type {
  CostEventReviewDto,
  DetectedQuestionReviewDto,
  ReviewCostByEventTypeDto,
  ReviewNamedCountDto,
  ReviewSessionAnalyticsDto,
  ReviewSessionTimelineDto,
  TranscriptChunkReviewDto,
} from "./contracts";

function sortedNamedCounts(map: Map<string, number>): ReviewNamedCountDto[] {
  return [...map.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([key, count]) => ({ key, count }));
}

export function buildReviewSessionAnalytics(
  transcript: TranscriptChunkReviewDto[],
  questions: DetectedQuestionReviewDto[],
  costEvents: CostEventReviewDto[],
): ReviewSessionAnalyticsDto {
  const transcriptChunkCount = transcript.length;
  const transcriptFinalChunkCount = transcript.filter((c) => !c.isPartial).length;
  const transcriptPartialChunkCount = transcriptChunkCount - transcriptFinalChunkCount;
  const transcriptTotalChars = transcript.reduce((sum, c) => sum + [...c.text].length, 0);

  let transcriptTimelineSpanSec: number | null = null;
  if (transcript.length > 0) {
    const minStart = Math.min(...transcript.map((c) => c.startSec));
    const maxEnd = Math.max(...transcript.map((c) => c.endSec));
    if (Number.isFinite(minStart) && Number.isFinite(maxEnd) && maxEnd >= minStart) {
      transcriptTimelineSpanSec = maxEnd - minStart;
    }
  }

  const transcriptDistinctSpeakers = new Set(transcript.map((c) => c.speaker)).size;
  const detectedQuestionCount = questions.length;

  let questionsWithAnySavedResponse = 0;
  let questionsWithFastHintResponse = 0;
  let questionsWithDeepThinkResponse = 0;
  let aiResponseTotalCount = 0;
  let aiResponseFastCount = 0;
  let aiResponseDeepThinkCount = 0;

  const typeCounts = new Map<string, number>();
  const stageCounts = new Map<string, number>();
  let confidenceSum = 0;

  for (const q of questions) {
    typeCounts.set(q.questionType, (typeCounts.get(q.questionType) ?? 0) + 1);
    stageCounts.set(q.detectionStage, (stageCounts.get(q.detectionStage) ?? 0) + 1);
    confidenceSum += q.confidence;

    let hasAny = false;
    let hasFast = false;
    let hasDeep = false;
    for (const r of q.responses) {
      aiResponseTotalCount += 1;
      hasAny = true;
      if (r.isDeepThink) {
        aiResponseDeepThinkCount += 1;
        hasDeep = true;
      } else {
        aiResponseFastCount += 1;
        hasFast = true;
      }
    }
    if (hasAny) {
      questionsWithAnySavedResponse += 1;
    }
    if (hasFast) {
      questionsWithFastHintResponse += 1;
    }
    if (hasDeep) {
      questionsWithDeepThinkResponse += 1;
    }
  }

  const questionsWithoutSavedResponse = Math.max(0, detectedQuestionCount - questionsWithAnySavedResponse);
  const hintCoverageRatio =
    detectedQuestionCount > 0 ? questionsWithAnySavedResponse / detectedQuestionCount : null;
  const detectionConfidenceAverage =
    detectedQuestionCount > 0 ? confidenceSum / detectedQuestionCount : null;

  const costMap = new Map<string, { totalUsd: number; eventCount: number }>();
  for (const e of costEvents) {
    const cur = costMap.get(e.eventType) ?? { totalUsd: 0, eventCount: 0 };
    cur.totalUsd += e.amountUsd;
    cur.eventCount += 1;
    costMap.set(e.eventType, cur);
  }
  const costByEventType: ReviewCostByEventTypeDto[] = [...costMap.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([eventType, v]) => ({
      eventType,
      totalUsd: v.totalUsd,
      eventCount: v.eventCount,
    }));

  const minStr = (xs: string[]) => (xs.length ? xs.reduce((a, b) => (a < b ? a : b)) : null);
  const maxStr = (xs: string[]) => (xs.length ? xs.reduce((a, b) => (a > b ? a : b)) : null);

  const timeline: ReviewSessionTimelineDto = {
    firstTranscriptChunkAt: minStr(transcript.map((c) => c.createdAt)),
    lastTranscriptChunkAt: maxStr(transcript.map((c) => c.createdAt)),
    firstDetectedQuestionAt: minStr(questions.map((q) => q.createdAt)),
    lastDetectedQuestionAt: maxStr(questions.map((q) => q.createdAt)),
    firstCostEventAt: minStr(costEvents.map((e) => e.createdAt)),
    lastCostEventAt: maxStr(costEvents.map((e) => e.createdAt)),
  };

  return {
    transcriptChunkCount,
    transcriptFinalChunkCount,
    transcriptPartialChunkCount,
    transcriptTotalChars,
    transcriptTimelineSpanSec,
    transcriptDistinctSpeakers,
    detectedQuestionCount,
    questionsWithAnySavedResponse,
    questionsWithFastHintResponse,
    questionsWithDeepThinkResponse,
    questionsWithoutSavedResponse,
    aiResponseTotalCount,
    aiResponseFastCount,
    aiResponseDeepThinkCount,
    hintCoverageRatio,
    questionTypeCounts: sortedNamedCounts(typeCounts),
    detectionStageCounts: sortedNamedCounts(stageCounts),
    costByEventType,
    detectionConfidenceAverage,
    timeline,
  };
}
