import {
  MOCK_SCRIPT_FINISHED_DETAIL,
  MOCK_USER_STOPPED_DETAIL,
  type AiResponseReviewDto,
  type AppSettingsDto,
  type CheatsheetDto,
  type CostEventReviewDto,
  type CostStreamEvent,
  type CredentialSlot,
  type DetectedQuestionReviewDto,
  type DomainProfileDto,
  type HintStreamEvent,
  type ProfileDto,
  type ReviewBundleDto,
  type SessionDto,
  type StatusStreamEvent,
  type StoryCardDto,
  type TranscriptChunkReviewDto,
  type TranscriptStreamEvent,
} from "../contracts";
import { buildReviewSessionAnalytics } from "../reviewAnalytics";
import {
  exportIncludesHintBodies,
  exportIncludesQuestionText,
  exportIncludesTranscript,
  normalizeRetentionMode,
  type RetentionPresetId,
} from "../retentionPolicy";

type ChannelLike<T> = {
  send: (message: T) => void | Promise<void>;
};

type StoredCredential = Partial<Record<CredentialSlot, string>>;
type StoredTranscript = TranscriptChunkReviewDto & { sessionId: string };

type DetectedQuestionRecord = {
  id: string;
  sessionId: string;
  transcriptChunkId: string;
  normalizedText: string;
  questionType: string;
  confidence: number;
  detectionStage: string;
  createdAt: string;
};

type AiResponseRecord = AiResponseReviewDto;
type CostEventRecord = CostEventReviewDto & { sessionId: string };

const HINT_PROMPT = `# hint\n\nШаблон для live-подсказки с секциями [TYPE], [ANSWER], [ADVICE].`;
const CLASSIFIER_PROMPT = `# classifier\n\nВозвращай QUESTION или NOT.`;
const BEHAVIORAL_PROMPT = `# behavioral\n\nДоменный behavioral-контекст.`;

function nowIso(): string {
  return new Date().toISOString();
}

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function err(code: string, message: string): never {
  throw { code, message };
}

function requireSessionId(value: string): string {
  const id = value.trim();
  if (!id) {
    err("INVALID_SESSION", "Укажите sessionId.");
  }
  return id;
}

function renderReviewMarkdown(bundle: ReviewBundleDto): string {
  const preset = normalizeRetentionMode(bundle.session.retentionMode);
  const lines: string[] = [
    "# InterviewForge — разбор сессии",
    "",
    "> Локальный экспорт без секретов.",
    "",
    `- Профиль: ${bundle.profileName}`,
    `- Домен: ${bundle.domainName}`,
    `- Сессия: ${bundle.session.id}`,
    `- Пресет: ${preset}`,
    `- Стоимость: $${bundle.costTotalUsd.toFixed(4)}`,
    "",
    "## Транскрипт",
  ];
  if (exportIncludesTranscript(preset)) {
    lines.push(...bundle.transcript.map((line) => `- ${line.speaker}: ${line.text}`));
  } else {
    lines.push("_(транскрипт не включён в экспорт по пресету)_");
  }
  lines.push("", "## Вопросы");
  bundle.questions.forEach((q, index) => {
    lines.push(`### ${index + 1}. ${q.questionType}`);
    if (exportIncludesQuestionText(preset)) {
      lines.push(q.normalizedText);
    } else {
      lines.push("_(текст вопроса не включён)_");
    }
    q.responses.forEach((r) => {
      lines.push(`- ${r.provider} · ${r.model} · $${r.estimatedCostUsd.toFixed(4)}`);
      if (exportIncludesHintBodies(preset)) {
        lines.push(`  ANSWER: ${r.answerText}`, `  ADVICE: ${r.adviceText}`);
      } else {
        lines.push("  _(подсказка не включена)_");
      }
    });
    lines.push("");
  });
  return lines.join("\n");
}

function validateSettings(dto: AppSettingsDto): void {
  const base = dto.litellmBaseUrl.trim();
  if (base) {
    let url: URL;
    try {
      url = new URL(base);
    } catch {
      err("INVALID_URL", "Укажите корректный URL LiteLLM (http или https).");
    }
    if (url.protocol !== "http:" && url.protocol !== "https:") {
      err("INVALID_URL", "Укажите корректный URL LiteLLM (http или https).");
    }
    if (url.username || url.password) {
      err(
        "URL_CREDENTIALS_FORBIDDEN",
        "URL не должен содержать логин и пароль — используйте отдельное поле ключа.",
      );
    }
  }
}

class MockBackend {
  private idCounter = 1000;
  private settings: AppSettingsDto = {
    schemaVersion: 1,
    litellmBaseUrl: "http://127.0.0.1:4000",
    defaultHintModel: "mock-fast",
    defaultClassifierModel: "mock-classifier",
    defaultDeepThinkModel: "mock-deep",
    primaryLanguage: "ru",
  };
  private credentials: StoredCredential = {};
  private profiles: ProfileDto[] = [];
  private storyCards: StoryCardDto[] = [];
  private cheatsheets: CheatsheetDto[] = [];
  private domains: DomainProfileDto[] = [];
  private sessions: SessionDto[] = [];
  private transcript: StoredTranscript[] = [];
  private detectedQuestions: DetectedQuestionRecord[] = [];
  private aiResponses: AiResponseRecord[] = [];
  private costEvents: CostEventRecord[] = [];
  private transcriptChannel?: ChannelLike<TranscriptStreamEvent>;
  private hintChannel?: ChannelLike<HintStreamEvent>;
  private costChannel?: ChannelLike<CostStreamEvent>;
  private statusChannel?: ChannelLike<StatusStreamEvent>;
  private mockTimers: number[] = [];
  private deepgramRunning = false;

  constructor() {
    this.seed();
  }

  private nextId(prefix: string): string {
    this.idCounter += 1;
    return `${prefix}-${this.idCounter}`;
  }

  private seed(): void {
    const profileId = "profile-seed-1";
    const domainId = "domain-behavioral";
    const reviewSessionId = "session-review-1";
    const draftSessionId = "session-draft-1";
    const createdAt = nowIso();

    this.profiles = [
      {
        id: profileId,
        name: "Automation Profile",
        resumeSummary: "Rust/Tauri engineer",
        targetRole: "Senior Engineer",
        targetCompany: "InterviewForge Labs",
        primaryLanguage: "ru",
        createdAt,
        updatedAt: createdAt,
      },
    ];

    this.storyCards = [
      {
        id: "story-seed-1",
        profileId,
        title: "Launch migration",
        situation: "Сроки были сжаты.",
        task: "Нужно было мигрировать продукт.",
        action: "Разбил миграцию на этапы и закрыл критические риски.",
        result: "Запустили без простоя.",
        tags: "migration,leadership",
        importance: 5,
        updatedAt: createdAt,
      },
    ];

    this.cheatsheets = [
      {
        id: "sheet-seed-1",
        profileId,
        title: "STAR reminders",
        markdownPath: "cheatsheets/star.md",
        updatedAt: createdAt,
      },
    ];

    this.domains = [
      {
        id: domainId,
        name: "Behavioral",
        promptPath: "behavioral.md",
        description: "Builtin behavioral domain",
        isBuiltin: true,
      },
    ];

    this.sessions = [
      {
        id: reviewSessionId,
        profileId,
        domainProfileId: domainId,
        status: "ended",
        retentionMode: "default",
        startedAt: createdAt,
        endedAt: createdAt,
        notes: "Seed review notes",
        tags: "seed,review",
      },
      {
        id: draftSessionId,
        profileId,
        domainProfileId: domainId,
        status: "draft",
        retentionMode: "default",
        startedAt: createdAt,
        endedAt: null,
        notes: "",
        tags: "",
      },
    ];

    const seedChunk: StoredTranscript = {
      id: "chunk-seed-1",
      sessionId: reviewSessionId,
      speaker: "interviewer",
      text: "Расскажите о случае, когда вы не уложились в срок.",
      startSec: 0,
      endSec: 5,
      isPartial: false,
      createdAt,
    };
    this.transcript = [seedChunk];
    this.detectedQuestions = [
      {
        id: "dq-seed-1",
        sessionId: reviewSessionId,
        transcriptChunkId: seedChunk.id,
        normalizedText: seedChunk.text,
        questionType: "Behavioral",
        confidence: 0.93,
        detectionStage: "seed",
        createdAt,
      },
    ];
    this.aiResponses = [
      {
        id: "hint-seed-1",
        detectedQuestionId: "dq-seed-1",
        provider: "litellm",
        model: "mock-fast",
        answerText: "Кратко опиши контекст, покажи личный вклад и результат.",
        adviceText: "Говори спокойно и не уходи в детали.",
        isDeepThink: false,
        promptTokens: 120,
        completionTokens: 60,
        estimatedCostUsd: 0.0012,
        createdAt,
      },
    ];
    this.costEvents = [
      {
        id: "cost-seed-1",
        sessionId: reviewSessionId,
        provider: "litellm",
        model: "mock-fast",
        eventType: "llm_hint",
        amountUsd: 0.0012,
        createdAt,
      },
    ];
  }

  private getProfile(profileId: string): ProfileDto {
    const item = this.profiles.find((p) => p.id === profileId);
    if (!item) {
      err("NOT_FOUND", "Профиль не найден.");
    }
    return item;
  }

  private getSession(sessionId: string): SessionDto {
    const item = this.sessions.find((s) => s.id === sessionId);
    if (!item) {
      err("NOT_FOUND", "Сессия не найдена.");
    }
    return item;
  }

  private getDetectedQuestion(detectedQuestionId: string): DetectedQuestionRecord {
    const item = this.detectedQuestions.find((q) => q.id === detectedQuestionId);
    if (!item) {
      err("NOT_FOUND", "Вопрос не найден.");
    }
    return item;
  }

  private sessionCostTotal(sessionId: string): number {
    return this.costEvents
      .filter((item) => item.sessionId === sessionId)
      .reduce((sum, item) => sum + item.amountUsd, 0);
  }

  private sendStatus(phase: string, detail: string | null, provider: string | null, model: string | null) {
    this.statusChannel?.send({
      kind: "phase",
      phase,
      detail,
      provider,
      model,
    });
  }

  private createDetectedQuestion(sessionId: string, text: string, questionType = "Behavioral"): string {
    const createdAt = nowIso();
    const chunkId = this.nextId("chunk");
    this.transcript.push({
      id: chunkId,
      sessionId,
      speaker: "interviewer",
      text,
      startSec: this.transcript.length * 5,
      endSec: this.transcript.length * 5 + 4,
      isPartial: false,
      createdAt,
    });
    this.transcriptChannel?.send({
      kind: "finalChunk",
      sessionId,
      chunkId,
      speaker: "interviewer",
      text,
      startSec: 0,
      endSec: 4,
    });

    const questionId = this.nextId("dq");
    const question: DetectedQuestionRecord = {
      id: questionId,
      sessionId,
      transcriptChunkId: chunkId,
      normalizedText: text,
      questionType,
      confidence: 0.91,
      detectionStage: "automation",
      createdAt,
    };
    this.detectedQuestions.push(question);
    this.transcriptChannel?.send({
      kind: "questionDetected",
      sessionId,
      chunkId,
      detectedQuestionId: questionId,
      normalizedText: text,
      confidence: question.confidence,
      detectionStage: question.detectionStage,
      questionType,
    });
    return questionId;
  }

  private buildHint(questionText: string, deepThink: boolean): { answer: string; advice: string; model: string; cost: number } {
    const answer = deepThink
      ? `- Назови архитектурный контекст\n- Объясни ключевое решение для вопроса: ${questionText}\n- Покажи trade-off и результат`
      : `- Кратко обозначь контекст\n- Скажи, что сделал лично по вопросу: ${questionText}\n- Заверши измеримым результатом`;
    const advice = deepThink
      ? "Дай более медленный и структурный ответ, сохраняя личный вклад."
      : "Держи ответ коротким и личным.";
    return {
      answer,
      advice,
      model: deepThink ? "mock-deep" : "mock-fast",
      cost: deepThink ? 0.0035 : 0.0015,
    };
  }

  private async emitHint(sessionId: string, detectedQuestionId: string, deepThink: boolean): Promise<string> {
    const dq = this.getDetectedQuestion(detectedQuestionId);
    const hintId = this.nextId("hint");
    const createdAt = nowIso();
    const built = this.buildHint(dq.normalizedText, deepThink);

    this.sendStatus("thinking", deepThink ? "automation deep think" : "automation fast hint", "litellm", built.model);
    this.hintChannel?.send({
      kind: "hintRunStarted",
      sessionId,
      hintId,
      isDeepThink: deepThink,
    });
    this.hintChannel?.send({
      kind: "answerDelta",
      sessionId,
      hintId,
      delta: built.answer,
    });
    this.hintChannel?.send({
      kind: "segmentComplete",
      sessionId,
      hintId,
      segment: "answer",
    });
    this.hintChannel?.send({
      kind: "adviceDelta",
      sessionId,
      hintId,
      delta: built.advice,
    });
    this.hintChannel?.send({
      kind: "segmentComplete",
      sessionId,
      hintId,
      segment: "advice",
    });
    this.hintChannel?.send({
      kind: "hintComplete",
      sessionId,
      hintId,
    });

    this.aiResponses.push({
      id: hintId,
      detectedQuestionId,
      provider: "litellm",
      model: built.model,
      answerText: built.answer,
      adviceText: built.advice,
      isDeepThink: deepThink,
      promptTokens: deepThink ? 260 : 140,
      completionTokens: deepThink ? 140 : 70,
      estimatedCostUsd: built.cost,
      createdAt,
    });
    const costEvent: CostEventRecord = {
      id: this.nextId("cost"),
      sessionId,
      provider: "litellm",
      model: built.model,
      eventType: deepThink ? "llm_deep_think" : "llm_hint",
      amountUsd: built.cost,
      createdAt,
    };
    this.costEvents.push(costEvent);
    this.costChannel?.send({
      kind: "lineItem",
      sessionId,
      amountUsd: built.cost,
      eventType: costEvent.eventType,
      provider: costEvent.provider,
      model: costEvent.model,
    });
    this.costChannel?.send({
      kind: "sessionTotal",
      sessionId,
      totalUsd: this.sessionCostTotal(sessionId),
      currency: "USD",
    });
    this.sendStatus("listening", "automation hint complete", "litellm", built.model);
    return hintId;
  }

  async invoke(command: string, args: Record<string, unknown> = {}): Promise<unknown> {
    switch (command) {
      case "load_app_settings":
        return clone(this.settings);
      case "save_app_settings": {
        const dto = clone((args.dto ?? args) as AppSettingsDto);
        validateSettings(dto);
        this.settings = dto;
        return null;
      }
      case "credential_present":
        return Boolean(this.credentials[args.slot as CredentialSlot]);
      case "save_credential":
        this.credentials[args.slot as CredentialSlot] = String(args.value ?? "");
        return null;
      case "delete_credential":
        delete this.credentials[args.slot as CredentialSlot];
        return null;
      case "list_profiles":
        return clone(this.profiles);
      case "create_profile": {
        const dto = args.dto ?? args;
        const id = this.nextId("profile");
        const createdAt = nowIso();
        this.profiles.push({
          id,
          name: String(dto.name ?? "Новый профиль"),
          resumeSummary: String(dto.resumeSummary ?? ""),
          targetRole: String(dto.targetRole ?? ""),
          targetCompany: String(dto.targetCompany ?? ""),
          primaryLanguage: String(dto.primaryLanguage ?? "ru"),
          createdAt,
          updatedAt: createdAt,
        });
        return id;
      }
      case "update_profile": {
        const dto = args.dto ?? args;
        const id = String(dto.id ?? "");
        const profile = this.getProfile(id);
        profile.name = String(dto.name ?? profile.name);
        profile.resumeSummary = String(dto.resumeSummary ?? profile.resumeSummary);
        profile.targetRole = String(dto.targetRole ?? profile.targetRole);
        profile.targetCompany = String(dto.targetCompany ?? profile.targetCompany);
        profile.primaryLanguage = String(dto.primaryLanguage ?? profile.primaryLanguage);
        profile.updatedAt = nowIso();
        return null;
      }
      case "delete_profile": {
        const id = String(args.id ?? "");
        this.profiles = this.profiles.filter((item) => item.id !== id);
        this.storyCards = this.storyCards.filter((item) => item.profileId !== id);
        this.cheatsheets = this.cheatsheets.filter((item) => item.profileId !== id);
        this.sessions = this.sessions.filter((item) => item.profileId !== id);
        return null;
      }
      case "list_story_cards":
        return clone(this.storyCards.filter((item) => item.profileId === String(args.profileId ?? "")));
      case "create_story_card": {
        const dto = args.dto ?? args;
        const id = this.nextId("story");
        this.storyCards.push({
          id,
          profileId: String(dto.profileId ?? ""),
          title: String(dto.title ?? "Story"),
          situation: String(dto.situation ?? ""),
          task: String(dto.task ?? ""),
          action: String(dto.action ?? ""),
          result: String(dto.result ?? ""),
          tags: String(dto.tags ?? ""),
          importance: Number(dto.importance ?? 0),
          updatedAt: nowIso(),
        });
        return id;
      }
      case "update_story_card": {
        const dto = args.dto ?? args;
        const item = this.storyCards.find((row) => row.id === String(dto.id ?? ""));
        if (!item) {
          err("NOT_FOUND", "Карточка не найдена.");
        }
        item.title = String(dto.title ?? item.title);
        item.situation = String(dto.situation ?? item.situation);
        item.task = String(dto.task ?? item.task);
        item.action = String(dto.action ?? item.action);
        item.result = String(dto.result ?? item.result);
        item.tags = String(dto.tags ?? item.tags);
        item.importance = Number(dto.importance ?? item.importance);
        item.updatedAt = nowIso();
        return null;
      }
      case "delete_story_card":
        this.storyCards = this.storyCards.filter((row) => row.id !== String(args.id ?? ""));
        return null;
      case "list_cheatsheets":
        return clone(this.cheatsheets.filter((item) => item.profileId === String(args.profileId ?? "")));
      case "create_cheatsheet": {
        const dto = args.dto ?? args;
        const id = this.nextId("sheet");
        this.cheatsheets.push({
          id,
          profileId: String(dto.profileId ?? ""),
          title: String(dto.title ?? "Sheet"),
          markdownPath: String(dto.markdownPath ?? "notes.md"),
          updatedAt: nowIso(),
        });
        return id;
      }
      case "update_cheatsheet": {
        const dto = args.dto ?? args;
        const item = this.cheatsheets.find((row) => row.id === String(dto.id ?? ""));
        if (!item) {
          err("NOT_FOUND", "Шпаргалка не найдена.");
        }
        item.title = String(dto.title ?? item.title);
        item.markdownPath = String(dto.markdownPath ?? item.markdownPath);
        item.updatedAt = nowIso();
        return null;
      }
      case "delete_cheatsheet":
        this.cheatsheets = this.cheatsheets.filter((row) => row.id !== String(args.id ?? ""));
        return null;
      case "list_domain_profiles":
        return clone(this.domains);
      case "create_domain_profile_custom": {
        const dto = args.dto ?? args;
        const id = this.nextId("domain");
        this.domains.push({
          id,
          name: String(dto.name ?? "Custom"),
          promptPath: String(dto.promptPath ?? "custom.md"),
          description: String(dto.description ?? ""),
          isBuiltin: false,
        });
        return id;
      }
      case "delete_domain_profile_custom": {
        const id = String(args.id ?? "");
        const before = this.domains.length;
        this.domains = this.domains.filter((item) => item.id !== id || item.isBuiltin);
        return before !== this.domains.length;
      }
      case "create_session_draft": {
        const dto = args.dto ?? args;
        const raw = String(dto.retentionMode ?? "default").trim();
        const allowed: RetentionPresetId[] = [
          "default",
          "keep_summary_drop_transcript",
          "keep_transcript_local",
          "minimal_session_record",
        ];
        if (!allowed.includes(raw as RetentionPresetId)) {
          err("INVALID_RETENTION_MODE", "Неизвестный пресет хранения.");
        }
        const id = this.nextId("session");
        this.sessions.unshift({
          id,
          profileId: String(dto.profileId ?? ""),
          domainProfileId: String(dto.domainProfileId ?? ""),
          status: "draft",
          retentionMode: raw,
          startedAt: nowIso(),
          endedAt: null,
          notes: "",
          tags: "",
        });
        return id;
      }
      case "update_session_retention": {
        const session = this.getSession(String(args.sessionId ?? ""));
        const raw = String(args.retentionMode ?? "").trim();
        const allowed: RetentionPresetId[] = [
          "default",
          "keep_summary_drop_transcript",
          "keep_transcript_local",
          "minimal_session_record",
        ];
        if (!allowed.includes(raw as RetentionPresetId)) {
          err("INVALID_RETENTION_MODE", "Неизвестный пресет хранения.");
        }
        session.retentionMode = raw;
        return null;
      }
      case "list_sessions_for_profile":
        return clone(this.sessions.filter((item) => item.profileId === String(args.profileId ?? "")));
      case "update_session_notes": {
        const session = this.getSession(String(args.sessionId ?? ""));
        session.notes = String(args.notes ?? "");
        session.tags = String(args.tags ?? "");
        return null;
      }
      case "review_bundle_for_session": {
        const sessionId = requireSessionId(String(args.sessionId ?? ""));
        const session = clone(this.getSession(sessionId));
        const profile = this.getProfile(session.profileId);
        const domain = this.domains.find((d) => d.id === session.domainProfileId);
        const transcript = this.transcript.filter((item) => item.sessionId === sessionId);
        const questions = this.detectedQuestions
          .filter((item) => item.sessionId === sessionId)
          .map<DetectedQuestionReviewDto>((item) => ({
            id: item.id,
            transcriptChunkId: item.transcriptChunkId,
            normalizedText: item.normalizedText,
            questionType: item.questionType,
            confidence: item.confidence,
            detectionStage: item.detectionStage,
            createdAt: item.createdAt,
            responses: this.aiResponses.filter((response) => response.detectedQuestionId === item.id),
          }));
        const costEvents = this.costEvents.filter((item) => item.sessionId === sessionId);
        const transcriptDto = clone(transcript.map(({ sessionId: _sid, ...rest }) => rest));
        const questionsDto = clone(questions);
        const costEventsDto = clone(costEvents);
        const analytics = buildReviewSessionAnalytics(transcriptDto, questionsDto, costEventsDto);
        return {
          session,
          profileName: profile.name,
          domainName: domain?.name ?? "(domain missing)",
          transcript: transcriptDto,
          questions: questionsDto,
          costEvents: costEventsDto,
          costTotalUsd: this.sessionCostTotal(sessionId),
          analytics,
        } satisfies ReviewBundleDto;
      }
      case "review_export_markdown": {
        const bundle = (await this.invoke("review_bundle_for_session", args)) as ReviewBundleDto;
        return renderReviewMarkdown(bundle);
      }
      case "register_stream_channels":
        this.transcriptChannel = (args.dto?.transcript ?? args.transcript) as ChannelLike<TranscriptStreamEvent>;
        this.hintChannel = (args.dto?.hint ?? args.hint) as ChannelLike<HintStreamEvent>;
        this.costChannel = (args.dto?.cost ?? args.cost) as ChannelLike<CostStreamEvent>;
        this.statusChannel = (args.dto?.status ?? args.status) as ChannelLike<StatusStreamEvent>;
        return null;
      case "clear_stream_channels":
        this.transcriptChannel = undefined;
        this.hintChannel = undefined;
        this.costChannel = undefined;
        this.statusChannel = undefined;
        this.mockTimers.forEach((id) => window.clearTimeout(id));
        this.mockTimers = [];
        return null;
      case "stream_emit_demo_fixture": {
        const sessionId = "demo-session";
        this.sendStatus("listening", "demo fixture", "demo", "fixture");
        this.transcriptChannel?.send({
          kind: "partialChunk",
          sessionId,
          chunkId: this.nextId("demo"),
          speaker: "interviewer",
          text: "Demo partial question",
          startSec: 0,
          endSec: 1,
        });
        this.costChannel?.send({
          kind: "sessionTotal",
          sessionId,
          totalUsd: 0.0025,
          currency: "USD",
        });
        return null;
      }
      case "list_prompt_files":
        return ["behavioral.md", "classifier.md", "hint.md"];
      case "read_prompt_file": {
        const name = String(args.name ?? "");
        if (name === "hint.md") return HINT_PROMPT;
        if (name === "classifier.md") return CLASSIFIER_PROMPT;
        if (name === "behavioral.md") return BEHAVIORAL_PROMPT;
        err("NOT_FOUND", "Файл промпта не найден.");
      }
      case "mock_transcript_engine_start": {
        const sessionId = requireSessionId(String(args.sessionId ?? ""));
        const session = this.getSession(sessionId);
        session.status = "live";
        this.sendStatus("recording", "mock starting", "mock", "mock-transcript");
        const partialId = window.setTimeout(() => {
          this.transcriptChannel?.send({
            kind: "partialChunk",
            sessionId,
            chunkId: this.nextId("chunk"),
            speaker: "interviewer",
            text: "Расскажите о проекте миграции",
            startSec: 0,
            endSec: 2,
          });
          this.sendStatus("listening", "mock partial", "mock", "mock-transcript");
        }, 50);
        const finalId = window.setTimeout(() => {
          this.createDetectedQuestion(sessionId, "Расскажите о проекте миграции, который вы вели.");
          this.sendStatus("listening", "mock final", "mock", "mock-transcript");
        }, 150);
        const scriptDoneId = window.setTimeout(() => {
          this.sendStatus("listening", MOCK_SCRIPT_FINISHED_DETAIL, "mock", "mock-transcript");
        }, 4000);
        this.mockTimers.push(partialId, finalId, scriptDoneId);
        return null;
      }
      case "mock_transcript_engine_stop":
        this.mockTimers.forEach((id) => window.clearTimeout(id));
        this.mockTimers = [];
        this.sendStatus("listening", MOCK_USER_STOPPED_DETAIL, "mock", "mock-transcript");
        return null;
      case "deepgram_stt_start":
        if (this.deepgramRunning) {
          err("ALREADY_RUNNING", "Deepgram STT уже запущен.");
        }
        this.deepgramRunning = true;
        this.sendStatus("listening", "deepgram connected", "deepgram", "nova-3");
        return null;
      case "deepgram_stt_stop":
        this.deepgramRunning = false;
        this.sendStatus("idle", "deepgram_session_idle", "deepgram", "nova-3");
        return null;
      case "deepgram_stt_push_pcm":
        return null;
      case "practice_register_typed_question": {
        const params = args.params ?? args;
        const sessionId = requireSessionId(String(params.sessionId ?? ""));
        return this.createDetectedQuestion(sessionId, String(params.questionText ?? ""), "Practice");
      }
      case "llm_run_hint":
        {
          const params = args.params ?? args;
        return this.emitHint(
          requireSessionId(String(params.sessionId ?? "")),
          String(params.detectedQuestionId ?? ""),
          Boolean(params.deepThink),
        );
        }
      default:
        err("UNSUPPORTED_COMMAND", `Mock automation backend does not support command: ${command}`);
    }
  }
}

let singleton: MockBackend | null = null;

export function getMockBackend(): MockBackend {
  if (!singleton) {
    singleton = new MockBackend();
  }
  return singleton;
}
