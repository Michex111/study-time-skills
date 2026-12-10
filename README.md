# Study Time skills for Claude

Claude skills that turn your course materials (lecture notes, slides, assignments, practice questions, past papers) into a study plan, then use that plan to summarise, quiz, test and challenge you, and track your progress on a GitHub-style dashboard.

Everything starts with **study-planner**. It analyses one lesson per run, researches it online from vetted sources, and saves the result as the **Study Time Memory**. Every other tool reads that memory, so its answers follow your lecturer's notation, methods and assessment style.

Where Claude can create files (Claude Code, or Cowork with a folder open), the memory is saved as `study-time-memory.md` next to your course materials. Otherwise it is kept at the end of study-planner's reply in the chat. You only see it when you ask: say **show memory**.

## The tools

| Tool | What it does |
|---|---|
| `study-planner` | Plans one lesson per run and builds the Study Time Memory. Say `next` to plan the following lesson. Always run first. |
| `lesson-summary` | Focused summary of one lesson, usable as soon as that lesson is planned |
| `breakdown` | Syllabus-style map of the course: objectives, topics and how each lesson is assessed |
| `summarise` | Revision summary across the lessons planned so far |
| `course-summary` | Detailed study guide for the whole course, one lecture per reply. Needs every lesson planned |
| `quiz-me` | Quiz on one named lesson, with feedback |
| `test-me` | Practice test in the style of your course, 20 questions by default, marked with weak areas |
| `answer` | Answers a question you give it, with working, in the course's own methods |
| `hone-skills` | Ten harder questions beyond lecture level, with full worked solutions |
| `progress` | Your dashboard: streaks, scores over time, weak points, reviews due, each course's status, flashcard export. Needs the Study Time tools |

## Two ways to install the same tools

This repository is a Claude Code plugin marketplace with two plugins. Install **one** of them, not both, so the skills don't compete for the same requests.

| Plugin | What you get | Use it when |
|---|---|---|
| `study-time` | One skill, `study-time`, that holds all ten tools. You pick a tool with a hashtag: `#study-planner`, `#quiz-me lecture 5`, `#test-me`, `#progress` | You want one skill and hashtag control |
| `study-time-suite` | The ten tools as ten separate skills | You want Claude to pick the right tool from plain requests like "quiz me on lecture 3" |

Both plugins also start the **Study Time tools** (an MCP server, see below). The skills use them when they are running and work as before when they are not.

## Install

### Claude Code

```
/plugin marketplace add Michex111/study-time-skills
/plugin install study-time@study-time-skills
```

Use `study-time-suite@study-time-skills` instead for the ten separate skills.

The plugin starts the Study Time tools with [uv](https://docs.astral.sh/uv/getting-started/installation/). Install uv once; the first start downloads the tools from this repository's GitHub release.

### Claude apps (claude.ai, desktop, Cowork)

Each skill uploads as its own zip.

1. Clone the repository and build the zips:

   ```
   git clone https://github.com/Michex111/study-time-skills.git
   cd study-time-skills
   bash scripts/package-skills.sh
   ```

2. In Claude, open **Settings > Capabilities > Skills** and upload either `dist/study-time.zip` alone, or the ten individual zips.

The skills work in the Claude apps without the tools. The dashboard, history and weak points need the tools, which run in Claude Code (and later in Claude Desktop as a desktop extension).

### Copy the folders yourself

Skills follow the standard layout: one folder per skill, with `SKILL.md` and its reference files inside. For Claude Code, copy a skill folder into `~/.claude/skills/` (personal) or `.claude/skills/` (one project).

## The Study Time tools

A small local program, written in Rust with a Python layer, that the skills call through MCP. Everything stays on your computer: one SQLite database for all your courses, and your `study-time-memory.md` files next to your course materials.

| What | Tools |
|---|---|
| Memory checker and organiser: a damaged or half-written memory file is caught before any skill trusts it, and the file is kept in canonical order with only the current copy of each block (backups in `.study-time/backups/`) | `memory_validate`, `memory_index` |
| Token-efficient reading: a skill asks for exactly the lines a step needs (a lesson's objectives, traps and question bank, or single items), and content already sent in the chat is not sent again | `memory_outline`, `memory_get`, `memory_search` |
| Dynamic saving: study-planner saves one lesson block, or a few changed keys, instead of rewriting the whole memory; the course index stays in step automatically | `memory_write_block`, `memory_patch` |
| Quiz and test history, weak points, mastery per objective, trends, streaks and a spaced-review schedule | `record_attempt`, `record_activity`, `get_weak_points`, `get_history`, `get_progress`, `due_reviews` |
| Dashboard and course progress pages (offline HTML) | `build_dashboard` |
| Course folder prep: PDFs, slides and documents to clean, ordered text with a manifest | `prep_course_folder` |
| Flashcards for Anki (CSV or `.apkg`) and Quizlet | `export_flashcards` |
| Website context for research: readable text only, focused on keywords, checked against the approved and do-not-use source lists, cached | `web_gather` |
| One course per chat: each chat stays on the course it started with, which keeps its context small | `course_list`, `course_status`, `session_status` |

Typical savings on a two-lesson course: loading one lesson for a quiz takes about a quarter of the tokens of reading the whole memory, and loading it again in the same chat takes none. The saving grows with every lesson you plan.

### The `study-time` command

The same features work from a terminal:

```
study-time validate "Documents/Claude/Study Time/Thermo"
study-time status
study-time dashboard
study-time serve                 # live dashboard on http://127.0.0.1:8765
study-time prep "Documents/Claude/Study Time/Thermo"
study-time export --format anki
study-time web https://openstax.org/... --keywords "sign convention"
study-time config                # where the config, database and pages live
```

Settings (one course per chat, weak-point thresholds, your name on the dashboard) live in `config.json`; `study-time config` shows where.

## Repository layout

```
.claude-plugin/marketplace.json        marketplace listing both plugins
src/                                   skill sources: edit skills here
  skills/<skill>/SKILL.md (+ own files), shared/*.md, bundle/SKILL.md, plugins/<plugin>/ metadata
plugins/                               generated from src/ by scripts/build_plugins.py: do not edit
  study-time/        .claude-plugin/plugin.json  .mcp.json  skills/study-time/
  study-time-suite/  .claude-plugin/plugin.json  .mcp.json  skills/<10 skills>/
core/                                  Rust crate study-time-core (+ stcore debug binary)
bindings/                              PyO3 module study_time._core
python/study_time/                     MCP server, CLI, dashboard, prep, flashcards, web
tests/                                 pytest, Playwright page checks, scenario data
scripts/build_plugins.py               regenerates plugins/ (CI checks it is up to date)
scripts/check_flowcharts.py            renders every flowchart with mmdc
scripts/package-skills.sh              builds dist/<skill>.zip for uploading to Claude apps
docs/implementation-plan.md            the v2 plan and its additions
```

Shared files (`formatting.md`, `memory-contract.md`, `question-delivery.md`, and the study-planner research files) are copied into each skill that uses them by the generator, so every skill works on its own.

## Development

```
uv venv && source .venv/bin/activate
uv pip install maturin pytest ruff playwright "mcp>=1.10" pydantic jinja2 platformdirs pypdf python-pptx python-docx genanki
maturin develop
cargo test -p study-time-core && pytest
python scripts/build_plugins.py        # after editing anything in src/
```

## Typical session

1. Add your lecture notes and any assignments or past papers.
2. Run `study-planner` (or `#study-planner`) to plan lesson 1. Say `next` for each following lesson, or `plan all`.
3. Use the other tools on the planned lessons, for example `#quiz-me lecture 2` or `#test-me`.
4. Check how you are doing with `#progress`. Keep one chat per course.

## Author

Chukwuebuka Madu ([@Michex111](https://github.com/Michex111))
