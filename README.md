# Study Time skills for Claude

Claude skills that turn your course materials (lecture notes, slides, assignments, practice questions, past papers) into a study plan, then use that plan to summarise, quiz, test and challenge you.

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

## Two ways to install the same tools

This repository is a Claude Code plugin marketplace with two plugins. Install **one** of them, not both, so the skills don't compete for the same requests.

| Plugin | What you get | Use it when |
|---|---|---|
| `study-time` | One skill, `study-time`, that holds all nine tools. You pick a tool with a hashtag: `#study-planner`, `#quiz-me lecture 5`, `#test-me` | You want one skill and hashtag control |
| `study-time-suite` | The nine tools as nine separate skills | You want Claude to pick the right tool from plain requests like "quiz me on lecture 3" |

## Install

### Claude Code

```
/plugin marketplace add Michex111/study-time-skills
/plugin install study-time@study-time-skills
```

Use `study-time-suite@study-time-skills` instead for the nine separate skills.

### Claude apps (claude.ai, desktop, Cowork)

Each skill uploads as its own zip.

1. Clone the repository and build the zips:

   ```
   git clone https://github.com/Michex111/study-time-skills.git
   cd study-time-skills
   bash scripts/package-skills.sh
   ```

2. In Claude, open **Settings > Capabilities > Skills** and upload either `dist/study-time.zip` alone, or the nine individual zips.

### Copy the folders yourself

Skills follow the standard layout: one folder per skill, with `SKILL.md` and its reference files inside. For Claude Code, copy a skill folder into `~/.claude/skills/` (personal) or `.claude/skills/` (one project).

## Repository layout

```
.claude-plugin/marketplace.json        marketplace listing both plugins
plugins/
  study-time/                          all-in-one plugin
    .claude-plugin/plugin.json
    skills/study-time/                 SKILL.md + one file per tool + shared files
  study-time-suite/                    separate-skills plugin
    .claude-plugin/plugin.json
    skills/
      study-planner/  lesson-summary/  breakdown/  summarise/  course-summary/
      quiz-me/  test-me/  answer/  hone-skills/
scripts/package-skills.sh              builds dist/<skill>.zip for uploading to Claude apps
```

Shared files (`formatting.md`, `memory-contract.md`, `question-delivery.md`, and the study-planner research files) are copied into each skill that uses them, so every skill works on its own.

## Typical session

1. Add your lecture notes and any assignments or past papers.
2. Run `study-planner` (or `#study-planner`) to plan lesson 1. Say `next` for each following lesson, or `plan all`.
3. Use the other tools on the planned lessons, for example `#quiz-me lecture 2` or `#test-me`.

## Author

Chukwuebuka Madu ([@Michex111](https://github.com/Michex111))
