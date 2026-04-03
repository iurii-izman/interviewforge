/**
 * Parses live hint LLM output into TYPE / ANSWER / ADVICE (docs/spec.md §10.2).
 * Safe on malformed input: never throws; returns issues[] for UI or logs.
 */

import validFullFixture from "@fixtures/expected/hint-parse/valid-full.txt?raw";
import type { HintParseIssueDto, ParsedHintOutputDto } from "./contracts";

/** Эталонный пример вывода для подстановки в UI (тот же текст, что `valid-full.txt`). */
export const HINT_OUTPUT_CONTRACT_SAMPLE = validFullFixture;

const SECTION_HEADER = /^\s*\[(TYPE|ANSWER|ADVICE)\]\s*(.*)$/i;

export type HintParseIssue = HintParseIssueDto;
export type ParsedHintOutput = ParsedHintOutputDto;

function findFirstHeaderIndex(lines: string[]): number {
  for (let j = 0; j < lines.length; j++) {
    if (SECTION_HEADER.test(lines[j])) {
      return j;
    }
  }
  return -1;
}

function joinSectionContent(
  tag: "type" | "answer" | "advice",
  inline: string,
  body: string,
): string {
  const bodyTrim = body.replace(/\s+$/u, "");
  const head = inline.trimEnd().trim();

  if (tag === "type") {
    if (head && bodyTrim) {
      return `${head}\n${bodyTrim}`.trim();
    }
    return (head || bodyTrim).trim();
  }

  if (head && bodyTrim) {
    return `${head}\n${bodyTrim}`.trim();
  }
  return (head || bodyTrim).trim();
}

/**
 * Full-document parser (post-stream or practice). Idempotent trim on outer whitespace only for empty check.
 */
export function parseHintOutput(raw: string): ParsedHintOutput {
  const issues: HintParseIssueDto[] = [];
  const normalized = raw.replace(/\r\n/g, "\n");
  const trimmedAll = normalized.trim();

  if (!trimmedAll) {
    return {
      typeLabel: null,
      answer: "",
      advice: "",
      issues: [
        {
          code: "EMPTY",
          message: "Пустой ввод — секций нет.",
        },
      ],
    };
  }

  const lines = normalized.split("\n");
  const firstHdr = findFirstHeaderIndex(lines);
  if (firstHdr < 0) {
    return {
      typeLabel: null,
      answer: "",
      advice: "",
      issues: [
        {
          code: "NO_SECTIONS",
          message:
            "Не найдено ни одной строки заголовка [TYPE], [ANSWER] или [ADVICE].",
        },
      ],
    };
  }

  for (let j = 0; j < firstHdr; j++) {
    if (lines[j].trim().length > 0) {
      issues.push({
        code: "LEADING_CONTENT",
        message:
          "Текст до первой секции не входит в разобранный результат и должен быть отброшен.",
      });
      break;
    }
  }

  let i = firstHdr;
  let typeLabel: string | null = null;
  let answer = "";
  let advice = "";
  const seen = { type: false, answer: false, advice: false };

  while (i < lines.length) {
    const m = lines[i].match(SECTION_HEADER);
    if (!m) {
      i += 1;
      continue;
    }

    const tag = m[1].toLowerCase() as "type" | "answer" | "advice";
    const inline = m[2] ?? "";
    i += 1;
    const bodyLines: string[] = [];
    while (i < lines.length && !SECTION_HEADER.test(lines[i])) {
      bodyLines.push(lines[i]);
      i += 1;
    }
    const bodyStr = bodyLines.join("\n");
    const content = joinSectionContent(tag, inline, bodyStr);

    if (tag === "type") {
      if (seen.type) {
        issues.push({
          code: "DUPLICATE_TYPE",
          message: "Повторный [TYPE] проигнорирован.",
        });
        continue;
      }
      seen.type = true;
      typeLabel = content.length > 0 ? content : null;
    } else if (tag === "answer") {
      if (seen.answer) {
        issues.push({
          code: "DUPLICATE_ANSWER",
          message: "Повторный [ANSWER] проигнорирован.",
        });
        continue;
      }
      seen.answer = true;
      answer = content;
    } else {
      if (seen.advice) {
        issues.push({
          code: "DUPLICATE_ADVICE",
          message: "Повторный [ADVICE] проигнорирован.",
        });
        continue;
      }
      seen.advice = true;
      advice = content;
    }
  }

  if (!seen.type && (seen.answer || seen.advice)) {
    issues.push({
      code: "MISSING_TYPE",
      message: "Секция [TYPE] отсутствует.",
    });
  }
  if (!seen.answer && (seen.type || seen.advice)) {
    issues.push({
      code: "MISSING_ANSWER",
      message: "Секция [ANSWER] отсутствует.",
    });
  }
  if (!seen.advice && (seen.type || seen.answer)) {
    issues.push({
      code: "MISSING_ADVICE",
      message: "Секция [ADVICE] отсутствует.",
    });
  }

  return { typeLabel, answer, advice, issues };
}

function runDevParseSmoke(): void {
  const r = parseHintOutput(validFullFixture);
  const wantType = "Behavioral | Technical | Case | Clarification | Coding";
  if (r.typeLabel !== wantType) {
    console.error("[hintOutputParse] smoke type mismatch", r.typeLabel);
  }
  if (!r.answer.includes("bullet 1")) {
    console.error("[hintOutputParse] smoke answer mismatch");
  }
  if (!r.advice.includes("One short coaching")) {
    console.error("[hintOutputParse] smoke advice mismatch");
  }
  const fatal = r.issues.filter((x) => x.code === "EMPTY" || x.code === "NO_SECTIONS");
  if (fatal.length > 0) {
    console.error("[hintOutputParse] smoke unexpected issues", r.issues);
  }
}

if (import.meta.env.DEV) {
  runDevParseSmoke();
}
