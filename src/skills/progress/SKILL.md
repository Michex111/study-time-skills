---
name: progress
description: Shows the student's study dashboard and progress from analysed course materials and past quizzes and tests, with streaks, scores over time, weak points, reviews due and where each course stands, and exports flashcards. Use when asking how am I doing, to show my dashboard, my weak points, quiz or test history, course progress, or flashcards.
---

# progress

Part of the **Study Time** bundle. Shows how the student is doing: a GitHub-style dashboard of activity and scores, each course's progress page, the weak points, the quiz and test history, the reviews due today, and flashcard exports. The numbers come from the Study Time tools, which record every quiz, test and summary. Without the tools it can still show where a course stands, from the Study Time Memory.

## Attached files

| File | Open at | Holds |
|---|---|---|
| `memory-contract.md` | K1, K7 | where the memory is, the gate, the tools (section 9), the fixed STOP messages |
| `formatting.md` | every step that writes text for the user | heading sizes, paragraphs, tables, call-outs |

## Rules that are never broken

1. Follow the flowchart node by node, in order. Never skip, merge or reorder nodes.
2. Never invent a number. Scores, streaks, mastery and weak points come only from the tools' replies. Without the tools, say they are not available and show only what the memory holds.
3. The memory is read-only and holds no history. Never write anything into it.
4. One course per chat. A request about one course that is not the course this chat already uses gets STOP-S (`memory-contract.md` section 3). The dashboard itself shows every course and is allowed in any chat, but it does not change which course the chat is for: a chat started in a course's folder is still that course's chat.
5. Do not print memory blocks or item codes in text the user reads. Name lessons and items in words ("Lesson 5, the sign convention for work").
6. Publish the dashboard as an artifact only when the user asks for it.

**Formatting.** Open `formatting.md` and follow it for everything the user reads.

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> K0["K0 Read request: dashboard, weak points, history, course status, reviews or flashcards"]
    K0 --> K1{"K1 Study Time tools connected?"}
    K1 -- "No" --> K1A{"K1a A Study Time Memory found?"}
    K1A -- "No" --> STOPR["STOP-R Ask for materials and end"]
    K1A -- "Yes" --> K1B["K1b Explain the tools are needed, show the text course status from the memory"]
    K1B --> DONE(["End"])
    K1 -- "Yes" --> K2{"K2 Which view?"}
    K2 -- "Dashboard" --> K3["K3 Build the dashboard with build_dashboard"]
    K3 --> K4["K4 Give the path, offer to publish it as an artifact"]
    K4 --> K5["K5 Three-line summary: streak, weakest course, top weak point"]
    K2 -- "Weak points, history, status, reviews" --> K6["K6 Call the tool for that view and show it as a table"]
    K2 -- "Flashcards" --> K7["K7 Export with export_flashcards and say how to import"]
    K5 --> K8["K8 Suggest next skills"]
    K6 --> K8
    K7 --> K8
    K8 --> DONE
```

## Step details

### K0 Read the request

| The user said | View |
|---|---|
| "show my dashboard", "my progress", "how am I doing", "my stats", "streak" | Dashboard |
| "my weak points", "what should I revise", "where am I weak" | Weak points |
| "quiz history", "my test scores", "what have I done" | History |
| "where does this course stand", "which lessons are planned", "course progress", "open gaps" | Course status |
| "what is due", "what should I review today" | Reviews |
| "flashcards", "Anki", "Quizlet", "export cards" | Flashcards |
| anything else about progress | Dashboard |

Keep any course, lesson or format the user named.

### K1 Study Time tools connected?

The tools are connected when tools whose names contain `study-time` and `build_dashboard` are available in this chat. Some apps list tools only after a search: if you have a tool search (such as ToolSearch), search for `study-time build_dashboard` before deciding. If nothing is found, or a first call fails because the tools are not reachable, answer No.

### K1a and K1b Without the tools

Find the Study Time Memory as `memory-contract.md` section 2 says. If there is none and no course materials, send STOP-R (`memory-contract.md` section 3) and end.

Otherwise say in one line: "The dashboard, scores and weak points need the Study Time tools, which run in Claude Code or Claude Desktop with the Study Time plugin. Here is where the course stands from your study plan." Then show, from the COURSE block's `lesson.index`, `course.gap.open` and `course.difficulty.top` lines:

```
## <course title>: course status
Planned <x> of <y> lessons.

| Lesson | Title | Planned | Balance verdict | Priority |

### Open gaps
### Hardest points so far
```

Write the verdicts in words ("balanced after supplement"), not codes.

### K2 Which view?

Use the view from K0.

### K3 Build the dashboard

Call `build_dashboard`. It writes `index.html` and a progress page for every course, and returns their paths. Each page works offline and is self-contained.

### K4 Give the path and offer to publish

Give the dashboard path as a link the user can open, and the progress page of this chat's course if there is one. Mention that `study-time serve` in a terminal shows a live version that updates after each quiz.

In a Claude app that can show artifacts, offer in one line to publish the dashboard as an artifact. Publish it only if the user says yes: then publish the `index.html` file exactly as written, without changing it.

### K5 Three-line summary

Use the `summary` in the `build_dashboard` reply (no other call is needed). Write three lines, in words:

1. **Streak:** the current and longest streak. For example "4-day streak, longest 9."
2. **Weakest course:** the course with the lowest mastery, with its mastery as a percentage, or "not enough quiz data yet".
3. **Top weak point:** the first weak point, in words, with its suggested next step.

### K6 Other views

| View | Tool | Show |
|---|---|---|
| Weak points | `get_weak_points` | a table: weak point, lesson, mastery, answers, trend, next step |
| History | `get_history` | a table of the latest attempts: date, what, lessons, score |
| Course status | `course_status` | the lesson table (planned or not, balance verdict, priority, bank size, mastery, last practised), then open gaps, hardest points and unread files |
| Reviews | `due_reviews` | what is due today, oldest first, each with its next step |

If a reply is empty, say so plainly, for example "No quizzes recorded yet: take one with `/quiz-me lesson 1`."

Mastery shows only with at least 2 answers. Where it is missing, write "not enough data yet". Trends are labelled improving or declining when they moved by 10 points or more over the last 14 days.

### K7 Flashcards

Call `export_flashcards` with the course (this chat's), the lessons named (or none for all planned lessons), the format the user asked for (`anki` CSV by default, `anki-apkg` for an Anki package, `quizlet` for Quizlet), and `weak_only: true` if the user asked for weak points only. Give the file path, the number of cards by kind, and the import steps from the reply's `how_to_import`.

### K8 Suggest next skills

Offer two or three that fit what was shown: `/quiz-me <lesson>` for the top weak point, `/test-me` when most lessons are planned, `/lesson-summary <lesson>` for a weak lesson, `/study-planner next` when lessons are still unplanned.

## Common mistakes

- Making up scores, streaks or weak points when the tools are not connected.
- Writing quiz results or progress into the Study Time Memory.
- Publishing the dashboard as an artifact without being asked.
- Showing a course status for another course in this chat. Send STOP-S.
- Printing item codes such as `L05.T1` in the summary lines.

## Study Time bundle

| Skill | Use it for |
|---|---|
| study-planner | builds the memory every other skill reads. Always runs first |
| quiz-me | a quiz on one lesson, recorded for the dashboard |
| test-me | a practice test across the course, recorded for the dashboard |
| hone-skills | harder questions beyond the lecture level |
| lesson-summary, summarise, course-summary | summaries to revise from |
| breakdown | a syllabus-style map of the course |
| answer | an explanation of any single question |

End the response with the **Next** and **Flow** lines described in `memory-contract.md` section 8.
