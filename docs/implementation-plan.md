# Study Time v2: implementation plan

This plan is for a Claude Code agent working in the `study-time-skills` repository. It turns Study Time from a set of instruction-only skills into an interactive plugin. A Rust core manages the data, Python exposes the tools, and the skills call those tools.

Read this file in full before starting. Work phase by phase (section 9). Don't start a phase until the previous phase's acceptance checks pass.

---

## 1. Goals

| # | Goal | Done when |
|---|---|---|
| G1 | **Reliable memory.** The Study Time Memory file is checked, indexed and kept tidy by code instead of by the model's care. | A damaged or half-written memory file is caught before any skill trusts it. The file is always rewritten in canonical order with only the current REV of each block. |
| G2 | **Quiz and test history.** Every quiz, test and hone-skills session is recorded per question, with the student's weak points. | After a quiz, its score and each missed objective and trap can be queried. Weak points update after every attempt. |
| G3 | **Progress tracking across sessions.** Scores, mastery and weak points are tracked over time. | The student can see trends per course, lesson and objective, and which weak points are improving. |
| G4 | **GitHub-style dashboard.** One page shows the student's activity and progress: quizzes, tests, summaries requested, and more. | `study-time dashboard` produces an interactive page with a contribution heatmap, course cards, an activity feed, score trends and weak points. |
| G5 | **Course progress page.** A page per course turns the memory into an at-a-glance status. | The page shows which lessons are planned, each lesson's balance verdict and priority, and every open gap. |
| G6 | **Course folder prep.** Lecture PDFs, slides and documents are turned into clean, ordered text before planning. | `prep_course_folder` outputs numbered text files plus a manifest that labels each file as notes or questions. |
| G7 | **Flashcard export.** Question banks, traps and easy-to-forget items export to Anki and Quizlet. | The export imports into Anki and Quizlet without errors. |
| G8 | **Skills use the tools without breaking the fallback.** Skills call the tools when they exist and keep working without them. | Every skill passes its scenarios both with and without the MCP server connected. |

### Non-goals (do not build)

- Cloud sync, accounts, multiple users, or a hosted server. Everything stays local.
- Gemini support. The Gemini zips stay as they are.
- Changing how study-planner analyses a lesson (the scoring, research or question-bank rules). This work changes where results are stored and read, not how they are worked out.

---

## 2. Requirements from the owner

1. Build it as an interactive skill and plugin.
2. Show a dashboard like GitHub's, with the student's current progress tracked from the quizzes and tests taken and the course summaries requested.
3. Track quiz and test history, store weak points, and track progress across quizzes and tests.
4. Include a progress page showing which lessons are planned, each lesson's balance verdict and priority, and any open gaps.
5. Include the earlier ideas: the memory checker, course folder prep, flashcard export and the progress page, plus splitting memory per course and SQLite history.
6. **Languages:** Rust does the low-level work (database management, indexing, and organising the memory file). Python exposes the tools.

---

## 3. Architecture

```
Claude (skills)                      Claude Code / Claude Desktop
   |  calls MCP tools
   v
Python package  study_time            MCP server, CLI, dashboard rendering,
   |  (PyO3 module study_time._core)   file extraction, flashcard export
   v
Rust crate  study-time-core           memory parser, validator, organiser,
   |                                   SQLite store, indexer, analytics
   v
SQLite database  +  study-time-memory.md files (one per course)
```

### Responsibilities

| Layer | Owns | Never does |
|---|---|---|
| **Rust core** (`core/`) | Parsing the memory format. Validating it against schema v1. Organising and rewriting the file (canonical order, highest REV only, atomic writes, backups). The SQLite schema and migrations. Indexing memory into tables and full-text search. Recording attempts and activity. All analytics: mastery, weak points, trends, streaks, heatmap counts, review scheduling. | Network calls, rendering HTML, reading PDFs |
| **Python bindings** (`bindings/`) | A thin PyO3 layer that converts Rust types to Python dicts and lists and Rust errors to Python exceptions. | Business logic |
| **Python package** (`python/study_time/`) | MCP tool definitions and input validation (pydantic). The CLI. Dashboard and progress page rendering. Course folder text extraction. Flashcard export. Locating config and data paths. | Writing SQL or parsing the memory format itself. It always goes through `_core`. |
| **Skills** (`plugins/`) | Deciding when to call a tool and what to pass. Teaching and quizzing, as now. | Writing to the database directly |

### Sources of truth

- **Course content:** the memory file (`study-time-memory.md`) stays the source of truth for what study-planner found. Only study-planner writes it. The Rust indexer copies it into the database for fast queries. The database copy can always be rebuilt from the file.
- **History:** quiz and test attempts, activity and review schedules live only in the database. They are never written into the memory file, which keeps the existing rule that the memory is read-only for every skill except study-planner.

---

## 4. Data storage

### 4.1 Locations

| Data | Default location | Override |
|---|---|---|
| Memory file | `<course folder>/study-time-memory.md`, one per course | the `memory_path` argument |
| Database | `<user data dir>/study-time/study-time.db`, found with `platformdirs` (on Windows: `%LOCALAPPDATA%\study-time\`) | the `STUDY_TIME_DB` environment variable or `--db` |
| Backups of memory files | `<course folder>/.study-time/backups/study-time-memory.<timestamp>.md`, keeping the last 20 | config |
| Generated pages | `<user data dir>/study-time/site/` | `--out` |

One database holds every course, so the dashboard can show all courses together. Courses are told apart by `course_id` (section 4.2).

### 4.2 SQLite schema (first version)

Use `rusqlite` with the `bundled` feature (FTS5 on), WAL mode, foreign keys on, and `PRAGMA user_version` for migrations. Migrations live in `core/migrations/NNNN_name.sql`.

```sql
-- course content (rebuilt from the memory file by the indexer)
course(course_id TEXT PK, title, code, level, institution, memory_path, memory_hash,
       memory_status, last_indexed_at, schema_version)
lesson(course_id, lesson_id, title, status, rev, verdict_note, verdict_balance,
       verdict_bank, verdict_final, research_tier, bank_size, priority, priority_reason,
       time_weight, target_depth, PK(course_id, lesson_id))
objective(course_id, lesson_id, objective_id, text, level, PK(course_id, lesson_id, objective_id))
item(course_id, lesson_id, item_id, kind, -- concept, definition, formula, method, example,
     -- emphasis, difficult, tricky, forgettable, supplement
     title, body, source, PK(course_id, lesson_id, item_id))
question(course_id, lesson_id, question_id, origin, -- P, X, D
         text, type, marks, level, objectives, needs, answer, PK(...))
gap(course_id, lesson_id, gap_id, text, status, closed_by, PK(...))  -- includes course-level open gaps
resource(course_id, resource_id, file, type, covers, read_status, PK(...))
memory_block(course_id, block, rev, raw_text, PK(course_id, block, rev))  -- every REV kept for audit
content_fts USING fts5(course_id, lesson_id, item_id, kind, text)

-- history (written only through record_* calls)
activity(activity_id PK, course_id, kind, -- quiz, test, hone, lesson_summary, summarise,
         -- course_summary, breakdown, answer, plan_lesson, flashcards_export
         scope, -- JSON list of lesson IDs
         started_at, finished_at, meta JSON)
attempt(attempt_id PK, activity_id FK, course_id, kind, format, -- MCQ, THEORY, MIXED
        n_questions, score, max_score, percent, channel) -- quiz_window or chat
attempt_item(attempt_id FK, position, question_ref, -- bank ID such as L05.P1, or "new:<hash>"
             question_text, lesson_id, objectives JSON, level, technique, -- hone-skills tag
             trouble_items JSON, -- e.g. ["L05.T1","L05.FG1"]
             correct INTEGER, marks_awarded, marks_total, error_type, user_answer_excerpt)
mastery(course_id, lesson_id, objective_id, score REAL, evidence_n, last_seen_at,
        PK(course_id, lesson_id, objective_id))  -- cached, recomputed by analytics
review(course_id, target_ref, -- objective or item ID
       ease, interval_days, due_at, last_result, PK(course_id, target_ref))
```

### 4.3 Course identity

`course_id` = a slug of `course.code` if it is stated, otherwise of `course.title`, plus a 6-character hash of the memory file's absolute path when two courses would clash. It's computed once in Rust and stored in the database.

---

## 5. Rust core (`core/`)

A library crate, `study-time-core`, plus a small binary, `stcore`, used for testing and debugging. Modules:

| Module | Does | Key details |
|---|---|---|
| `memory::parse` | Reads blocks from a file or string. | Accepts blocks anywhere in the text, so it also works on a pasted chat reply. Handles the exact header and footer lines from schema section 1. Splits `key: value` on the first `: `, values on ` :: `, and fields on ` \| `. Keeps line numbers for error messages. |
| `memory::model` | Typed structs: `CourseBlock`, `LessonBlock`, `Item`, `Question`, and so on. | Unknown keys are kept, not dropped, so a newer schema doesn't lose data. |
| `memory::validate` | **The memory checker.** | Implements schema section 1 (block rules) and section 4 (minimum content per lesson) as numbered rules, each with an ID such as `R1.3` or `R4.4`, a severity (ERROR or WARN), a block, a line and a message. ERROR examples: missing footer, two blocks with the same name and REV, a blank value, a COMPLETE lesson without objectives, a lesson index REV that doesn't match the block REV. WARN examples: fewer than 2 questions per objective, a `basis: RESEARCHED` line without a URL. |
| `memory::organise` | Rewrites the file in canonical form. | Keeps only the highest REV of each block, orders COURSE first and then lessons by number, keeps every key in its original order, writes to a temp file then renames (atomic), backs up first, and never changes content. A round-trip test must prove organise then parse equals parse. |
| `memory::split` | Splits a file that holds several courses into one file per course. | Used when an older combined file is found. |
| `store` | Opens the database, runs migrations, applies settings, gives typed queries. | One writer at a time, with `busy_timeout` set. |
| `index` | Copies a validated memory file into the content tables and FTS. | Skips unchanged files by `memory_hash`. Replaces one course's content in a single transaction and never touches history tables. |
| `history` | `record_activity`, `record_attempt`. | Checks that lesson, objective and question IDs exist in the indexed course. Unknown IDs are a WARN that's stored, not a failure, because a quiz may use new questions. |
| `analytics` | Mastery, weak points, trends, streaks, heatmap counts, review schedule. | See section 5.1. All functions are pure, run from the database, and are unit tested with fixed clocks. |

### 5.1 Analytics rules (starting definitions, tune later)

- **Mastery per objective:** a weighted share of correct answers over that objective's attempt items. Recent answers count more, with a 14-day half-life. Partial theory marks count as `marks_awarded / marks_total`. Mastery is shown only with at least 2 pieces of evidence; otherwise it says "not enough data".
- **Weak point:** an objective with mastery below 0.6 and at least 2 pieces of evidence, or a trouble item (tricky, forgettable or difficult) missed 2 or more times in the last 5 times it came up. Rank by `(1 - mastery) x lesson time_weight x recency`.
- **Improving / declining:** compare mastery over the last 14 days with the 14 days before that. A change of 0.1 or more is labelled.
- **Streak:** consecutive local-time days with at least one activity.
- **Heatmap:** activity count per day for the last 52 weeks, with 5 intensity buckets made from quantiles of the student's own counts, like GitHub's.
- **Review schedule:** a simple SM-2 variant for each objective and trouble item, updated by every attempt item. `due_reviews` returns what's due today.

---

## 6. Python package (`python/study_time/`)

Built with **maturin** as one wheel holding both the Rust extension and the Python code. Python 3.10 or later. Dependencies: `mcp` (official Python SDK, FastMCP), `pydantic`, `jinja2`, `platformdirs`, `pypdf`, `python-pptx`, `python-docx`. Optional: `genanki` for `.apkg` export.

### 6.1 MCP tools

All tools return JSON. Errors come back as `{ "ok": false, "error": { "code", "message", "hint" } }` and never as stack traces.

| Tool | Purpose | Called by |
|---|---|---|
| `memory_validate(memory_path)` | Runs the checker and returns pass/fail with the rule list. | every skill at G1 |
| `memory_index(memory_path)` | Validates, organises (with a backup), then indexes. Returns course_id and lesson statuses. | study-planner after saving |
| `memory_get(course_id, scope, parts)` | Returns only the blocks or items asked for, for example L05's objectives, question bank and tricky items. This saves tokens compared with reading the whole file. | every dependent skill |
| `memory_search(course_id, query)` | Full-text search over course content. | answer (mapping a question to lessons) |
| `course_list()` / `course_status(course_id)` | Lists courses, and shows a course's lesson table with verdicts, priority and gaps. | dashboard and progress skill, breakdown |
| `record_activity(course_id, kind, scope, meta)` | Logs a skill run such as a summary, breakdown or answer. | the summary skills, breakdown, answer, study-planner |
| `record_attempt(course_id, kind, format, channel, items[])` | Logs a marked quiz or test with per-question results and returns the score and updated weak points. | quiz-me, test-me, hone-skills at the marking step |
| `get_weak_points(course_id, scope?, limit?)` | Ranked weak points with evidence. | test-me and quiz-me blueprints, dashboard skill |
| `get_history(course_id?, kind?, since?, limit?)` | Past attempts and activity. | dashboard skill |
| `get_progress(course_id, scope?)` | Mastery per lesson and objective, trend labels. | dashboard skill, course-summary |
| `due_reviews(course_id?)` | Objectives and items due for review today. | dashboard skill, quiz-me suggestions |
| `build_dashboard(out?)` | Writes the dashboard and every course's progress page, and returns the file paths. | dashboard skill |
| `prep_course_folder(folder)` | Extracts text and writes a manifest (section 6.3). | study-planner at P2 |
| `export_flashcards(course_id, scope?, format)` | Writes Anki or Quizlet files. | dashboard skill, or on request |

### 6.2 CLI (`study-time`)

The same features for people and for testing: `study-time validate|index|organise|status|history|weak|dashboard|serve|prep|export|mcp`.

- `study-time serve` runs the dashboard on `127.0.0.1` and refreshes the page when the database changes.
- `study-time mcp` starts the MCP server over stdio.

### 6.3 Course folder prep

- Inputs: PDF, PPTX, DOCX, TXT and MD files.
- Output: `<course folder>/.study-time/prep/NN_<name>.txt` and `manifest.json`, with one entry per file giving its type guess (`LECTURE-NOTE`, `SLIDES`, `ASSIGNMENT`, `PRACTICE`, `PAST-PAPER`, `SYLLABUS`, `OTHER`), lecture number, page or slide count and whether extraction succeeded.
- Order and type are guessed from file names and the first page's text, such as "Lecture 5", "Week 3" or "Assignment 2".
- Scanned PDFs with no text layer are marked `read: FAILED` with a hint. No OCR in v2.
- Never modify the original files.

### 6.4 Flashcard export

- **Anki:** a CSV that Anki's importer accepts, and optionally an `.apkg` via genanki.
- **Quizlet:** a tab-separated term and definition file.
- Cards come from question banks (question to answer), tricky items (trap to how to avoid it), forgettable items (detail to memory hook) and formulas (name to formula with conditions).
- Tags: course, lesson, item kind.
- An optional weak-points-only deck.
- Exporting is logged as an activity.

---

## 7. Dashboard and progress pages

The pages are static HTML generated with Jinja2. CSS and JS are inline, with no CDN or network calls, so they work offline and can be published as a Claude artifact unchanged. Data is embedded as JSON in the page. Charts are inline SVG drawn by small hand-written JS with no chart library. Support light and dark themes and phone width.

### 7.1 Dashboard (`index.html`), GitHub profile style

| Section | GitHub equivalent | Content |
|---|---|---|
| Header | profile card | Totals: quizzes, tests, questions answered, average score, current and longest streak |
| Contribution heatmap | contribution graph | Activity per day over 52 weeks. Hovering shows the date and a breakdown such as "2 quizzes, 1 summary". A year switcher if there is more than a year of data. |
| Course cards | pinned repositories | One card per course: title and code, lessons planned of total (progress bar), mastery %, last activity, open gaps count. Links to its progress page. |
| Activity feed | activity overview | Newest first: "Took quiz on Lesson 5: 7/10", "Requested course summary: lectures 1 to 3", "Planned Lesson 6". Filter by course and kind. |
| Score trend | (none) | Line chart of test and quiz percent over time per course, with markers per attempt |
| Weak points | (none) | Ranked list: objective or trap, lesson, mastery, evidence count, trend arrow, suggested next step such as "/quiz-me lesson 5" |
| Due for review | (none) | Items due today from the review schedule |

### 7.2 Course progress page (`course/<course_id>.html`)

- **Lesson table:** lesson, title, status (COMPLETE, PENDING or RESEARCH-PENDING, shown as planned or not planned), balance verdict (`verdict.final`, with `verdict.note` underneath), priority with reason, question bank size, mastery, last practised.
- **Open gaps:** every `course.gap.open.*` line and every lesson `gap` with status OPEN, linked to its lesson.
- **Resources:** each file with its type and read status (INDEXED, FULL or FAILED).
- **Top difficulties:** from `course.difficulty.top.*`.
- **Summary bar:** lessons planned of total, memory status, last updated.

### 7.3 Interactivity

- Tabs: Overview, Courses, History, Weak points.
- Filters: course and date range.
- Sortable tables, hover tooltips, and a theme toggle that is remembered in browser storage, wrapped in try/catch.
- In `serve` mode the page polls a local `/data.json` and updates without a full reload.

---

## 8. Skill changes

### 8.1 New skill: `progress` (tag `#progress`; plugin skill `progress`)

Handles requests such as "show my dashboard", "how am I doing", "my weak points", "quiz history" and "where does this course stand". Its flowchart:

1. Are the tools available? If not, explain that the dashboard needs the Study Time tools (Claude Code or Claude Desktop), and offer the text-only course status built from the memory as now.
2. Call `build_dashboard`.
3. Give the path, or in a Claude app publish the page as an artifact.
4. Summarise in three lines: streak, the course with the lowest mastery, and the top weak point.
5. Suggest next skills.

### 8.2 Changes to existing skills (both plugins)

| Skill | Step | Change |
|---|---|---|
| all dependent skills | G1 to G5 | If `memory_validate` and `memory_get` are available, use them for the gate and for reading. If validation returns ERROR, send STOP-P with the rule list and ask the user to run study-planner. If the tools aren't available, keep the current text-reading gate unchanged. |
| study-planner | P2 | If `prep_course_folder` is available and course files are in a folder, run it and read the prepared text in manifest order. |
| study-planner | P15 | After saving the memory file, call `memory_index`. If indexing reports ERROR, fix the block and save again, at most two tries. |
| quiz-me, test-me, hone-skills | blueprint | If `get_weak_points` is available, at least 30% of questions target the top weak points in scope. Tell the user in one line. |
| quiz-me, test-me, hone-skills | marking (T6 and equivalents) | After marking, call `record_attempt` with every question's result, objectives, trouble items and error type. Show the returned weak point changes in **What to do next**. |
| summarise, lesson-summary, course-summary, breakdown, answer | delivery | Call `record_activity` with the scope. |
| memory-contract | rules | Add: "History is stored by the tools in the Study Time database, never in the memory file." The memory stays read-only. |

### 8.3 Keep the two plugins in sync automatically

Today the shared files are copied by hand into ten folders. Replace that with a source tree and a generator:

- `src/skills/<skill>/` holds each skill's own files, and `src/shared/` holds the shared files.
- `scripts/build_plugins.py` writes `plugins/study-time-suite/skills/*` (separate skills, each with copies of the shared files it uses) and `plugins/study-time/skills/study-time/` (the all-in-one skill, with each skill's SKILL.md body as `<skill>.md`).
- CI fails if `plugins/` doesn't match a fresh build.

---

## 9. Phases and acceptance checks

| Phase | Build | Acceptance checks |
|---|---|---|
| **0. Repo setup** | Cargo workspace (`core`, `bindings`), `pyproject.toml` with maturin, `python/study_time/`, the `src/` skills tree and generator (8.3), lint and format settings (`rustfmt`, `clippy -D warnings`, `ruff`), and a GitHub Actions CI skeleton | `cargo test`, `pytest` and `build_plugins.py --check` all run green on an empty implementation. Plugins are unchanged byte for byte after the generator first runs. |
| **1. Memory checker and organiser** | `memory::parse`, `model`, `validate`, `organise`, `split`, and the `stcore validate`/`organise` commands | Fixtures pass: valid course, missing footer, duplicate REV, older REV after newer, blank value, COMPLETE lesson with no objectives, combined two-course file, a block pasted inside chat text. Organise is idempotent and round-trips. Never loses a line (property test with `proptest`). |
| **2. Store and indexer** | Migrations, `store`, `index`, FTS | Indexing the fixture course fills every table with the expected row counts. Re-indexing an unchanged file is skipped. Editing one lesson replaces only that course's content and leaves history untouched. |
| **3. Bindings and MCP memory tools** | PyO3 module, `memory_validate`, `memory_index`, `memory_get`, `memory_search`, `course_list`, `course_status`, and the CLI equivalents | MCP Inspector lists the tools, and each returns valid JSON for the fixtures. Errors follow the error shape. A wheel builds and installs on Windows, macOS and Linux in CI. |
| **4. History and analytics** | `history`, `analytics`, `record_activity`, `record_attempt`, `get_weak_points`, `get_history`, `get_progress`, `due_reviews` | Scripted scenario: 5 quizzes over 3 weeks on a fixture course give the expected mastery values, weak point ranking, trend labels, streak and heatmap counts, with a fixed clock. |
| **5. Dashboard and progress pages** | Templates, `build_dashboard`, `study-time serve` | Snapshot tests of the generated HTML for the scenario data. The page loads with no network requests (checked with Playwright). Heatmap, cards, feed, trend, weak points and the progress page lesson table all show the expected values. Works at 375 px width and in dark mode. |
| **6. Prep and flashcards** | `prep_course_folder`, `export_flashcards` | Sample folder: PDFs, a PPTX and a DOCX give an ordered manifest, and a scanned PDF is marked FAILED. The exported CSV imports into Anki (checked by parsing with Anki's rules, or by a manual check documented in the PR). |
| **7. Skill integration** | Section 8 changes in `src/`, the new `progress` skill, and the regenerated plugins | `claude plugin validate .` passes. Every changed flowchart renders with `mmdc`. Scenario checklist run by hand in Claude Code: plan a lesson, quiz, test, summary, dashboard, both with the MCP server on and off. |
| **8. Packaging and release** | `.mcp.json` in both plugins, release workflow, README update | A fresh machine can `/plugin marketplace add Michex111/study-time-skills`, install a plugin, and have the `study-time` MCP server start and answer `course_list`. |

### 9.1 Plugin MCP configuration (phase 8)

Each plugin gets a `.mcp.json` at its root that starts the server:

```json
{
  "mcpServers": {
    "study-time": {
      "command": "uvx",
      "args": ["--from", "study-time-tools", "study-time", "mcp"]
    }
  }
}
```

Publish the wheels to PyPI as `study-time-tools`, or to GitHub Releases if PyPI is not wanted (see section 12). Document that the student needs `uv` installed. Claude Desktop and Cowork support is a later step: package as a desktop extension (`.mcpb`) using the same server.

---

## 10. Repository layout (target)

```
.claude-plugin/marketplace.json
plugins/                         generated, do not edit by hand
  study-time/       .claude-plugin/plugin.json  .mcp.json  skills/study-time/...
  study-time-suite/ .claude-plugin/plugin.json  .mcp.json  skills/<10 skills>/...
src/
  skills/<skill>/SKILL.md (+ own reference files)
  shared/formatting.md memory-contract.md question-delivery.md ...
core/                            Rust crate study-time-core (+ bin stcore)
  src/memory/{parse,model,validate,organise,split}.rs
  src/{store,index,history,analytics}.rs
  migrations/
  tests/fixtures/
bindings/                        PyO3 crate -> study_time._core
python/study_time/
  server.py  cli.py  paths.py  prep.py  flashcards.py
  dashboard/{render.py, templates/, static/}
tests/                           pytest, Playwright page checks, scenario data
scripts/build_plugins.py  scripts/package-skills.sh
docs/implementation-plan.md
Cargo.toml  pyproject.toml  CLAUDE.md  README.md
```

---

## 11. Engineering rules for the agent

1. Write tests first for parser and validator rules. Every validator rule ID has at least one failing and one passing fixture.
2. No business logic in Python that duplicates Rust. If Python needs a computed value, add it to the core.
3. Never write to a memory file except through `memory::organise` or `index`, which back up first. Never write history into the memory file.
4. All timestamps are stored in UTC and shown in local time. Analytics take a clock argument so tests can fix the time.
5. Fixture memory files are made up for tests. Don't use the owner's real course materials in the repo.
6. Edit skills only in `src/` and regenerate `plugins/`. Keep the existing skill behaviour, wording style and fallback paths. Every skill must still work with no tools connected.
7. Commit per phase step with clear messages, and keep CI green.
8. Windows is the owner's main platform. Test paths with spaces (for example `Documents\Claude\Study Time`) and make sure CI includes Windows.

---

## 12. Open decisions (ask the owner before the phase that needs them)

| Decision | Needed by | Default if no answer |
|---|---|---|
| Publish wheels on PyPI, or only on GitHub Releases? | Phase 8 | GitHub Releases, with `uvx --from <release wheel URL>` |
| One database for all courses, or one per course folder? | Phase 2 | One per user (section 4.1) |
| Weak point and mastery thresholds (0.6 mastery, 14-day half-life, 30% of questions on weak points) | Phase 4 | As written, all set in config |
| Should the dashboard also be published as a Claude artifact automatically in Claude apps, or only on request? | Phase 7 | Only on request |
| Student name shown on the dashboard header | Phase 5 | Read from config, otherwise left blank |
| Repository visibility (currently public) | Phase 8 | Leave as the owner set it |

---

## 13. Additions from the owner (built with v2)

| # | Addition | How it is built |
|---|---|---|
| A1 | **One chat per course.** Each chat session works on a single course, so its context holds one course only. | `core/src/session.rs`: every MCP server process (one per chat) binds to the first course it uses; a call for another course returns `SESSION_COURSE_MISMATCH` with a "start a new chat" hint. Skills send **STOP-S** (`memory-contract.md` section 3, study-planner rule 12, router rule 9), with or without the tools. The CLI is exempt; owners can turn the rule off with `"one_course_per_chat": false` in config. |
| A2 | **Maximum token efficiency in indexing and reading.** | Indexing is incremental per block (`block_state` hashes) and skips unchanged files. Reads go through `memory_get`: line-level `memory_line` table, per-skill presets, single items (`L05.T1`), `omit_fields`, `brief`, a token budget with `next_offset`, and **delta reads** (content already sent in the chat is reported as `unchanged`, not resent). `memory_outline` gives a ~150-token overview. Tool replies are compact JSON (no pretty-printing, no duplicated structured output). |
| A3 | **Dynamic memory file updating.** | `memory_write_block` (send only the new or rebuilt blocks) and `memory_patch` (send only changed keys). The core raises stale REVs, keeps `lesson.index.*`, `memory.status` and `memory.last.update` in step, refuses blocks with ERRORs, backs up, writes atomically and re-indexes. study-planner saves each lesson as soon as it is written (P14) and patches the COURSE block at P15 instead of rewriting it. |
| A4 | **Website context gathering script.** | `python/study_time/web.py`, tool `web_gather`, CLI `study-time web`: approved / blocked / unlisted source policy read from `approved-sources.md`, robots.txt, readable-text extraction (TeX maths kept), keyword-focused sections within a token budget with an outline for follow-up reads, SQLite cache (30 days), and a ready `reference` line with author and date for the vetting check. |

### Decisions taken with the plan's defaults (section 12)

- Wheels: GitHub Releases (`uvx --find-links <release assets page> --from study-time-tools==<version>`), not PyPI.
- One database per user.
- Thresholds as written, all in `config.json` (`study-time config` prints its path and the settings in force).
- Dashboard published as an artifact only on request.
- Student name from config, blank otherwise.
- Repository visibility unchanged.
