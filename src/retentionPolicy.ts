/** Local retention preset ids (mirror `retention_preset.rs` + SQLite `session.retention_mode`). */

export const RETENTION_PRESET_IDS = [
  "default",
  "keep_summary_drop_transcript",
  "keep_transcript_local",
  "minimal_session_record",
] as const;

export type RetentionPresetId = (typeof RETENTION_PRESET_IDS)[number];

const LABELS: Record<RetentionPresetId, string> = {
  default: "Полная запись",
  keep_summary_drop_transcript: "Краткая запись без сырого транскрипта",
  keep_transcript_local: "Транскрипт только локально (не в экспорт)",
  minimal_session_record: "Минимальная запись (метаданные и стоимость)",
};

const SHORT_HELP: Record<RetentionPresetId, string> = {
  default: "Разбор и Markdown-файл включают транскрипт, тексты вопросов и подсказок.",
  keep_summary_drop_transcript:
    "В «Разборе» и в экспорте не показывается сырой транскрипт; вопросы и подсказки остаются. SQLite не очищается автоматически.",
  keep_transcript_local:
    "В «Разборе» транскрипт виден на этом компьютере; в скачанный Markdown он не попадает.",
  minimal_session_record:
    "В «Разборе» и в экспорте скрыты тексты транскрипта, формулировок вопросов и тел подсказок; остаются сводка, аналитика по числам и таблица стоимости.",
};

export function normalizeRetentionMode(raw: string): RetentionPresetId {
  const t = raw.trim();
  if ((RETENTION_PRESET_IDS as readonly string[]).includes(t)) {
    return t as RetentionPresetId;
  }
  return "default";
}

export function retentionPresetLabel(id: RetentionPresetId): string {
  return LABELS[id];
}

export function retentionPresetShortHelp(id: RetentionPresetId): string {
  return SHORT_HELP[id];
}

export function reviewUiShowTranscript(id: RetentionPresetId): boolean {
  return id === "default" || id === "keep_transcript_local";
}

export function reviewUiShowQuestionText(id: RetentionPresetId): boolean {
  return id !== "minimal_session_record";
}

export function reviewUiShowHintBodies(id: RetentionPresetId): boolean {
  return id !== "minimal_session_record";
}

export function exportIncludesTranscript(id: RetentionPresetId): boolean {
  return id === "default";
}

export function exportIncludesQuestionText(id: RetentionPresetId): boolean {
  return id !== "minimal_session_record";
}

export function exportIncludesHintBodies(id: RetentionPresetId): boolean {
  return id !== "minimal_session_record";
}
