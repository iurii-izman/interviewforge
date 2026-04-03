PRAGMA foreign_keys = ON;

CREATE TABLE profile (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  resume_summary TEXT NOT NULL DEFAULT '',
  target_role TEXT NOT NULL DEFAULT '',
  target_company TEXT NOT NULL DEFAULT '',
  primary_language TEXT NOT NULL DEFAULT 'ru',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE domain_profile (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  prompt_path TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  is_builtin INTEGER NOT NULL DEFAULT 0 CHECK (is_builtin IN (0, 1))
);

CREATE TABLE story_card (
  id TEXT PRIMARY KEY NOT NULL,
  profile_id TEXT NOT NULL REFERENCES profile (id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  situation TEXT NOT NULL DEFAULT '',
  task TEXT NOT NULL DEFAULT '',
  action TEXT NOT NULL DEFAULT '',
  result TEXT NOT NULL DEFAULT '',
  tags TEXT NOT NULL DEFAULT '',
  importance INTEGER NOT NULL DEFAULT 0,
  updated_at TEXT NOT NULL
);

CREATE INDEX idx_story_card_profile ON story_card (profile_id);

CREATE TABLE cheatsheet (
  id TEXT PRIMARY KEY NOT NULL,
  profile_id TEXT NOT NULL REFERENCES profile (id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  markdown_path TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE INDEX idx_cheatsheet_profile ON cheatsheet (profile_id);

CREATE TABLE session (
  id TEXT PRIMARY KEY NOT NULL,
  profile_id TEXT NOT NULL REFERENCES profile (id) ON DELETE CASCADE,
  domain_profile_id TEXT NOT NULL REFERENCES domain_profile (id) ON DELETE RESTRICT,
  status TEXT NOT NULL,
  retention_mode TEXT NOT NULL DEFAULT 'default',
  started_at TEXT NOT NULL,
  ended_at TEXT,
  notes TEXT NOT NULL DEFAULT '',
  tags TEXT NOT NULL DEFAULT ''
);

CREATE INDEX idx_session_profile ON session (profile_id);

CREATE TABLE transcript_chunk (
  id TEXT PRIMARY KEY NOT NULL,
  session_id TEXT NOT NULL REFERENCES session (id) ON DELETE CASCADE,
  speaker TEXT NOT NULL,
  text TEXT NOT NULL,
  start_sec REAL NOT NULL,
  end_sec REAL NOT NULL,
  is_partial INTEGER NOT NULL DEFAULT 0 CHECK (is_partial IN (0, 1)),
  created_at TEXT NOT NULL
);

CREATE INDEX idx_transcript_chunk_session ON transcript_chunk (session_id);

CREATE TABLE detected_question (
  id TEXT PRIMARY KEY NOT NULL,
  session_id TEXT NOT NULL REFERENCES session (id) ON DELETE CASCADE,
  transcript_chunk_id TEXT NOT NULL REFERENCES transcript_chunk (id) ON DELETE CASCADE,
  normalized_text TEXT NOT NULL,
  question_type TEXT NOT NULL,
  confidence REAL NOT NULL,
  detection_stage TEXT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE INDEX idx_detected_question_session ON detected_question (session_id);

CREATE TABLE ai_response (
  id TEXT PRIMARY KEY NOT NULL,
  detected_question_id TEXT NOT NULL REFERENCES detected_question (id) ON DELETE CASCADE,
  provider TEXT NOT NULL,
  model TEXT NOT NULL,
  answer_text TEXT NOT NULL,
  advice_text TEXT NOT NULL,
  is_deep_think INTEGER NOT NULL DEFAULT 0 CHECK (is_deep_think IN (0, 1)),
  prompt_tokens INTEGER NOT NULL,
  completion_tokens INTEGER NOT NULL,
  estimated_cost_usd REAL NOT NULL,
  created_at TEXT NOT NULL
);

CREATE INDEX idx_ai_response_question ON ai_response (detected_question_id);

CREATE TABLE cost_event (
  id TEXT PRIMARY KEY NOT NULL,
  session_id TEXT NOT NULL REFERENCES session (id) ON DELETE CASCADE,
  provider TEXT NOT NULL,
  model TEXT NOT NULL,
  event_type TEXT NOT NULL,
  amount_usd REAL NOT NULL,
  created_at TEXT NOT NULL
);

CREATE INDEX idx_cost_event_session ON cost_event (session_id);
