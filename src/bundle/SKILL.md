---
name: study-time
description: Study toolkit for a course with a planner, breakdown, summaries, quizzes, tests, question answering, harder practice and a progress dashboard. Use when studying a course from lecture notes and choosing a tool with a hash tag such as #test-me, #summarise or #progress.
---

# study-time

One skill that holds the whole **Study Time** bundle. The user picks a sub-skill with a `#` tag. Each sub-skill is a file in this skill. `study-planner.md` is the foundation: it builds the Study Time Memory that every other sub-skill reads.

## Sub-skills

| Tag | Open and follow | What it does |
|---|---|---|
| `#study-planner` | `study-planner.md` | plans one lesson per run: analyses it, researches online, saves it to the Study Time Memory. `next` plans the following lesson |
| `#breakdown` | `breakdown.md` | syllabus-style map of the course |
| `#lesson-summary` | `lesson-summary.md` | summary of one lesson, usable as soon as that lesson is planned |
| `#summarise` | `summarise.md` | revision summary across the planned lessons |
| `#course-summary` | `course-summary.md` | detailed guide to the whole course, one lecture per reply. Needs every lesson planned |
| `#quiz-me` | `quiz-me.md` | quiz on one lesson, which the user must name |
| `#test-me` | `test-me.md` | practice test, 20 questions by default |
| `#answer` | `answer.md` | answers a question the user provides |
| `#hone-skills` | `hone-skills.md` | 10 harder questions beyond the lecture level |
| `#progress` | `progress.md` | dashboard of activity and scores, weak points, history, course status, reviews due, flashcard export |

Shared files used by the sub-skills: `formatting.md`, `memory-contract.md`, `question-delivery.md`, `memory-schema.md`, `balance-scoring.md`, `research-protocol.md`, `approved-sources.md`.

## Rules that are never broken

1. Follow the flowchart below node by node, then follow the chosen sub-skill file in full, including its own flowchart. Never skip, merge or reorder nodes.
2. Run exactly one sub-skill per request: the one the tag names.
3. Never do a sub-skill's work from memory of what it "probably says". Open its file every time.
4. Inside this skill, wherever a sub-skill file says to run or use "the study-planner skill", open `study-planner.md` and follow it in full. Wherever it names another Study Time skill, it means the sub-skill file of that name. STOP-P is sent only if `study-planner.md` cannot be opened.
5. A bare **next**, **continue** or **plan all** with no tag continues the sub-skill used last in this conversation (the next lesson for study-planner, the next lecture for course-summary).
6. Format everything the user reads as `formatting.md` says.
7. study-planner comes first. Every other sub-skill passes its gate (G1 to G5) and runs `study-planner.md` when the Study Time Memory is missing, stale or incomplete. If there are no course materials and no memory, the sub-skill stops and asks for them.
8. When suggesting next steps to the user, show sub-skills as tags, for example `#quiz-me lecture 5`.
9. One course per chat. A chat is working on a course from the first moment any of these is true: it was started in that course's folder, it has read, planned, quizzed, tested or summarised that course, or the user has been asking about that course. A dashboard of every course does not count. If the request is about a different course than the one this chat already uses, send STOP-S from `memory-contract.md` section 3 and end.
10. When the Study Time tools are connected (Claude Code or Claude Desktop with the plugin), the sub-skill files say where to use them (`memory-contract.md` section 9). Without them every sub-skill works as written.

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> R0["R0 Read the request and look for a # tag"]
    R0 --> R1{"R1 Is there a # tag?"}
    R1 -- "Yes" --> R2{"R2 Does the tag match a sub-skill?"}
    R1 -- "No" --> R3{"R3 Does the request clearly fit one sub-skill?"}
    R2 -- "No" --> MENU["MENU Show the sub-skill list and ask which one"]
    R3 -- "No" --> MENU
    R2 -- "Yes" --> R4["R4 Open the sub-skill file"]
    R3 -- "Yes" --> R4
    R4 --> R5["R5 Follow that file in full, starting at its first node"]
    R5 --> R6["R6 Close with Next tags and the Flow line"]
    R6 --> DONE(["End"])
```

## Step details

### R0 Read the request

Find the `#` tag and keep everything else as the request for the sub-skill, for example `#quiz-me lecture 5, 15 questions, theory`.

### R1 Is there a # tag?

A tag is `#` followed by a name, with or without the hyphen (`#test-me`, `#testme`, `#test me`).

### R2 Does the tag match a sub-skill?

Match against the ten tags in the table. Accept obvious spellings: `#summarize` is `#summarise`, `#planner` is `#study-planner`, `#quiz` is `#quiz-me`, `#test` is `#test-me`, `#dashboard` and `#stats` are `#progress`. If nothing matches, go to MENU.

### R3 Does the request clearly fit one sub-skill?

With no tag, choose a sub-skill only when the request names its job plainly ("test me on this course" is `#test-me`). If two could fit, or none does, go to MENU. Do not guess.

### MENU

> Which Study Time tool do you want? `#study-planner`, `#lesson-summary`, `#breakdown`, `#summarise`, `#course-summary`, `#quiz-me`, `#test-me`, `#answer`, `#hone-skills` or `#progress`. If this is a new course, start with `#study-planner`.

Then end and wait.

### R4 Open the sub-skill file

Open the file named in the table. If it cannot be opened, say so and end. Do not improvise the sub-skill.

### R5 Follow that file in full

Start at its first flowchart node and obey its rules, its gate, its checks and its output layout, opening the shared files at the steps that name them.

### R6 Close

End with the **Next** line (as tags) and the **Flow** line, starting the Flow line with the router nodes, for example `Flow: R1 tag, R2 #test-me, G1 found, ...`.

## Common mistakes

- Answering the request directly without opening the sub-skill file.
- Running a sub-skill before study-planner when no Study Time Memory exists.
- Picking a sub-skill by guesswork when the request is unclear. Show the menu.
- Sending STOP-P because "study-planner is another skill". Here it is the file `study-planner.md`.
