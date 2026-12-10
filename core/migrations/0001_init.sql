-- Study Time database, schema 1.
-- Course content tables are rebuilt from the memory files by the indexer.
-- History tables are written only through record_* calls and never touched by the indexer.

CREATE TABLE course (
  course_id        TEXT PRIMARY KEY,
  title            TEXT NOT NULL,
  code             TEXT,
  level            TEXT,
  institution      TEXT,
  memory_path      TEXT NOT NULL UNIQUE,
  memory_hash      TEXT,
  memory_status    TEXT NOT NULL DEFAULT 'OK',   -- OK, WARNINGS, ERRORS, DAMAGED
  memory_progress  TEXT,                          -- memory.status: IN-PROGRESS or COMPLETE
  last_indexed_at  TEXT,
  last_updated     TEXT,                          -- memory.last.update
  schema_version   TEXT,
  course_rev       INTEGER,
  lessons_total    INTEGER NOT NULL DEFAULT 0,
  lessons_complete INTEGER NOT NULL DEFAULT 0,
  errors           INTEGER NOT NULL DEFAULT 0,
  warnings         INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE lesson (
  course_id       TEXT NOT NULL REFERENCES course(course_id) ON DELETE CASCADE,
  lesson_id       TEXT NOT NULL,
  number          INTEGER NOT NULL,
  title           TEXT,
  status          TEXT,
  rev             INTEGER NOT NULL DEFAULT 0,
  verdict_note    TEXT,
  verdict_balance TEXT,
  verdict_bank    TEXT,
  verdict_final   TEXT,
  research_tier   TEXT,
  bank_size       INTEGER NOT NULL DEFAULT 0,
  priority        TEXT,
  priority_reason TEXT,
  time_weight     REAL,
  target_depth    INTEGER,
  PRIMARY KEY (course_id, lesson_id)
);

CREATE TABLE objective (
  course_id    TEXT NOT NULL,
  lesson_id    TEXT NOT NULL,          -- COURSE for course objectives
  objective_id TEXT NOT NULL,
  text         TEXT,
  level        INTEGER,
  PRIMARY KEY (course_id, lesson_id, objective_id)
);

CREATE TABLE item (
  course_id TEXT NOT NULL,
  lesson_id TEXT NOT NULL,
  item_id   TEXT NOT NULL,
  kind      TEXT NOT NULL,             -- concept, definition, formula, method, example, emphasis,
                                       -- difficult, tricky, forgettable, supplement, reference
  title     TEXT,
  body      TEXT,
  source    TEXT,
  PRIMARY KEY (course_id, lesson_id, item_id)
);

CREATE TABLE question (
  course_id   TEXT NOT NULL,
  lesson_id   TEXT NOT NULL,
  question_id TEXT NOT NULL,
  origin      TEXT,                    -- P, X, D
  text        TEXT,
  type        TEXT,
  marks       TEXT,
  level       INTEGER,
  objectives  TEXT,
  needs       TEXT,
  answer      TEXT,
  PRIMARY KEY (course_id, lesson_id, question_id)
);

CREATE TABLE gap (
  course_id TEXT NOT NULL,
  lesson_id TEXT NOT NULL,             -- COURSE for course.gap.open.*
  gap_id    TEXT NOT NULL,
  text      TEXT,
  status    TEXT,                      -- OPEN or CLOSED
  closed_by TEXT,
  PRIMARY KEY (course_id, lesson_id, gap_id)
);

CREATE TABLE resource (
  course_id   TEXT NOT NULL,
  resource_id TEXT NOT NULL,
  file        TEXT,
  type        TEXT,
  covers      TEXT,
  read_status TEXT,
  PRIMARY KEY (course_id, resource_id)
);

-- Every REV ever indexed, for audit.
CREATE TABLE memory_block (
  course_id  TEXT NOT NULL,
  block      TEXT NOT NULL,
  rev        INTEGER NOT NULL,
  raw_text   TEXT NOT NULL,
  block_hash TEXT NOT NULL,
  indexed_at TEXT NOT NULL,
  PRIMARY KEY (course_id, block, rev)
);

-- The current REV of every block, one row per line, for token-efficient reads.
CREATE TABLE memory_line (
  course_id TEXT NOT NULL,
  block     TEXT NOT NULL,
  seq       INTEGER NOT NULL,
  key       TEXT NOT NULL,
  value     TEXT NOT NULL,
  part      TEXT NOT NULL,             -- objectives, questions, tricky, meta, index, ...
  item_id   TEXT,
  PRIMARY KEY (course_id, block, seq)
);
CREATE INDEX memory_line_part ON memory_line (course_id, block, part);

-- Which block hash is currently indexed, to skip unchanged blocks.
CREATE TABLE block_state (
  course_id  TEXT NOT NULL,
  block      TEXT NOT NULL,
  rev        INTEGER NOT NULL,
  block_hash TEXT NOT NULL,
  PRIMARY KEY (course_id, block)
);

CREATE VIRTUAL TABLE content_fts USING fts5 (
  course_id UNINDEXED, lesson_id UNINDEXED, item_id UNINDEXED, kind UNINDEXED, text,
  tokenize = 'porter unicode61'
);

-- ---------- history ----------

CREATE TABLE activity (
  activity_id INTEGER PRIMARY KEY AUTOINCREMENT,
  course_id   TEXT,
  kind        TEXT NOT NULL,           -- quiz, test, hone, lesson_summary, summarise, course_summary,
                                       -- breakdown, answer, plan_lesson, flashcards_export, ...
  scope       TEXT NOT NULL DEFAULT '[]',
  started_at  TEXT NOT NULL,
  finished_at TEXT NOT NULL,
  meta        TEXT NOT NULL DEFAULT '{}',
  session_id  TEXT
);
CREATE INDEX activity_course_time ON activity (course_id, finished_at);

CREATE TABLE attempt (
  attempt_id  INTEGER PRIMARY KEY AUTOINCREMENT,
  activity_id INTEGER NOT NULL REFERENCES activity(activity_id) ON DELETE CASCADE,
  course_id   TEXT NOT NULL,
  kind        TEXT NOT NULL,           -- quiz, test, hone
  format      TEXT,                    -- MCQ, THEORY, MIXED
  n_questions INTEGER NOT NULL,
  score       REAL NOT NULL,
  max_score   REAL NOT NULL,
  percent     REAL NOT NULL,
  channel     TEXT,                    -- quiz_window or chat
  warnings    TEXT NOT NULL DEFAULT '[]'
);

CREATE TABLE attempt_item (
  attempt_id          INTEGER NOT NULL REFERENCES attempt(attempt_id) ON DELETE CASCADE,
  position            INTEGER NOT NULL,
  question_ref        TEXT NOT NULL,   -- bank ID such as L05.P1, or new:<hash>
  question_text       TEXT,
  lesson_id           TEXT,
  objectives          TEXT NOT NULL DEFAULT '[]',
  level               INTEGER,
  technique           TEXT,
  trouble_items       TEXT NOT NULL DEFAULT '[]',
  correct             INTEGER,
  marks_awarded       REAL NOT NULL,
  marks_total         REAL NOT NULL,
  error_type          TEXT,
  user_answer_excerpt TEXT,
  answered_at         TEXT NOT NULL,
  PRIMARY KEY (attempt_id, position)
);
CREATE INDEX attempt_item_lesson ON attempt_item (lesson_id);

CREATE TABLE mastery (
  course_id    TEXT NOT NULL,
  lesson_id    TEXT NOT NULL,
  objective_id TEXT NOT NULL,
  score        REAL,
  evidence_n   INTEGER NOT NULL,
  last_seen_at TEXT,
  PRIMARY KEY (course_id, lesson_id, objective_id)
);

CREATE TABLE review (
  course_id     TEXT NOT NULL,
  target_ref    TEXT NOT NULL,         -- L05.O2 or L05.T1
  ease          REAL NOT NULL,
  interval_days REAL NOT NULL,
  reps          INTEGER NOT NULL DEFAULT 0,
  due_at        TEXT NOT NULL,
  last_result   REAL,
  last_seen_at  TEXT,
  PRIMARY KEY (course_id, target_ref)
);

-- ---------- chat sessions (one course per chat) ----------

CREATE TABLE chat_session (
  session_id    TEXT PRIMARY KEY,
  course_id     TEXT,
  client        TEXT,
  started_at    TEXT NOT NULL,
  last_seen_at  TEXT NOT NULL,
  served_tokens INTEGER NOT NULL DEFAULT 0,
  saved_tokens  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE session_served (
  session_id TEXT NOT NULL,
  part_key   TEXT NOT NULL,            -- <course>/<block>:<part>
  hash       TEXT NOT NULL,
  tokens     INTEGER NOT NULL,
  served_at  TEXT NOT NULL,
  PRIMARY KEY (session_id, part_key)
);

-- ---------- web pages fetched for research ----------

CREATE TABLE web_cache (
  url          TEXT PRIMARY KEY,
  final_url    TEXT,
  fetched_at   TEXT NOT NULL,
  status       INTEGER,
  content_type TEXT,
  title        TEXT,
  site         TEXT,
  text         TEXT NOT NULL,
  text_hash    TEXT NOT NULL,
  meta         TEXT NOT NULL DEFAULT '{}'
);
