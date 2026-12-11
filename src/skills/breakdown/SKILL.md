---
name: breakdown
description: Lays out a course like a syllabus from analysed course materials, giving each lesson its objectives, topics, noteworthy points and how it is assessed. Use when asking for a course breakdown, outline, overview or what each lecture covers.
---

# breakdown

Part of the **Study Time** bundle. Lays the course out like a syllabus, with a little more detail than a syllabus gives: what each lesson covers, what is noteworthy about it, and how it is tested. Everything comes from the Study Time Memory.

## Attached files

| File | Open at | Holds |
|---|---|---|
| `memory-contract.md` | G1 | where the memory is, the gate, the key reference, the fixed STOP messages |
| `formatting.md` | every step that writes text for the user | heading sizes, paragraphs, indentation, equation layout, call-outs |

## Rules that are never broken

1. Follow the flowchart node by node, in order. Never skip, merge or reorder nodes.
2. Pass the gate before writing. Never build the breakdown from the raw course files, from file names, or from general knowledge of the subject.
3. No memory and no course materials means STOP-R: ask for the materials and end.
4. The memory is read-only.
5. Every lesson in the lesson index appears in the breakdown. Planned lessons get a full card. Lessons not planned yet get a row in the map marked "not planned yet" and no card.
6. Keep it a breakdown: a few lines per item. Full explanations belong to summarise and course-summary.
7. Nothing invented. A field with no data in the memory is shown as "not stated".

**Formatting.** Open `formatting.md` and follow it for everything the user reads: one title, headers and sub-headers for the three text sizes, short paragraphs, clean indentation, every formula and worked solution typeset as maths, and no memory codes in the text.

**Partly planned courses.** The course does not have to be fully planned. With no lesson named, work on the lessons planned so far and tell the user in one line which lessons are not included yet.

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> B0["B0 Read request: whole course or named lessons"]
    B0 --> G1{"G1 Study Time Memory found?"}
    G1 -- "No" --> G2{"G2 Course materials present?"}
    G2 -- "No" --> STOPR["STOP-R Ask for materials and end"]
    G2 -- "Yes" --> G3["G3 Run study-planner with the brief, wait for the memory"]
    G1 -- "Yes" --> G4{"G4 Memory fresh? All course materials listed?"}
    G3 -- "Memory written" --> G4
    G3 -- "study-planner unavailable or failed twice" --> STOPP["STOP-P Ask user to run study-planner and end"]
    G4 -- "No" --> G3
    G4 -- "Yes" --> G5{"G5 Lessons in scope found and COMPLETE?"}
    G5 -- "Lesson not in course" --> STOPL["STOP-L Show lesson list and ask"]
    G5 -- "PENDING" --> G3
    G5 -- "Yes" --> B1["B1 Write the course header"]
    B1 --> B2["B2 Write the course map table"]
    B2 --> B3["B3 Write one card per lesson"]
    B3 --> B4["B4 Write the study order and dependencies"]
    B4 --> B5{"B5 Breakdown check: all checks pass?"}
    B5 -- "No" --> B5A["B5a Add what is missing"]
    B5A --> B5
    B5 -- "Yes" --> B6["B6 Deliver with next skills, record the activity"]
    B6 --> DONE(["End"])
```

## Step details

### B0 Read the request

Scope is the whole course unless the user names lessons (`memory-contract.md` section 7).

### G1 to G5 The gate

Open `memory-contract.md`. Section 2 says where the memory can be, section 3 gives the gate in full, section 6 explains the keys, and section 9 says how to use the Study Time tools when they are connected. Before G1, check whether they are connected as section 9 says (some apps list them only after a tool search for `study-time`). If they are, do not read the memory file yourself; use them: `memory_validate` at G1, `memory_outline` at G4 and G5, and `memory_get` with the `breakdown` preset to load the memory (add `brief: true` for the lesson cards' topic lists). If the user asks about a different course than the one this chat already uses, send STOP-S (`memory-contract.md` section 3) and end. The gate in short:

| Node | Question or action | If yes | If no |
|---|---|---|---|
| G1 | Is a Study Time Memory found? It is made of blocks that start with `===== STUDY-TIME-MEMORY`, in a file named `study-time-memory.md` (in the working folder, the project's files, or attached to the chat), in this chat, or in an earlier chat of this project that can be read in full. | go to G4 | go to G2 |
| G2 | Are course materials present? Lecture notes, slides, assignments, practice questions, past papers or a syllabus, as attached files, files in the working folder or project, or pasted text. | go to G3 | send STOP-R and end |
| G3 | Run the study-planner skill in full with the brief below and wait until it has written the memory. Did it write the memory? | go to G4 | if study-planner cannot be used, or after two failed runs, send STOP-P and end |
| G4 | Is every course material present now listed in the memory's `resource.*` lines? (If only the memory is present and no course files, the answer is yes.) | go to G5 | go to G3 so study-planner updates the memory |
| G5 | Is the scope ready? A lesson the user named must be in `lesson.index` and COMPLETE. With no lesson named, the scope is every lesson that is COMPLETE so far. | the gate is passed. If some lessons are not planned yet, say in one line that they are not included | named lesson not in the course: send STOP-L and end. Named lesson PENDING: go to G3 to plan that one lesson. No lesson COMPLETE at all: go to G3 to plan the first lesson |

A lesson marked RESEARCH-PENDING passes G5, with one line telling the user that its online research has not run yet.

> **STOP-R:** I can't do this yet because there are no course materials here. Please upload or add your **lecture notes**, plus your **assignments, practice questions and past papers** if you have them. Then ask me again.

> **STOP-P:** I need the **study-planner** skill to analyse your materials first, and I can't use it from here. Please make sure study-planner is turned on in your Skills settings, run it once on these materials, then ask me again.

> **STOP-L:** That lesson isn't in this course. The lessons I have are: <list `lesson.index` as "L05: title">. Which one do you want?

If G3 is needed, send this brief:

```
STUDY-PLANNER BRIEF
caller: breakdown
mode: STANDARD
scope: whole course
focus: Establish the structure of the course: every lesson with its objectives, topics, prerequisites, emphasised details and how it is assessed, so the course can be laid out like a syllabus.
Run every step of the study-planner flowchart with no steps skipped. When the memory for this scope is written, print the readiness summary only and return control to breakdown.
```

### B1 Course header

From the COURSE block: title, code, level, the course objectives, and how the course is assessed (format, command verbs, depth profile).

### B2 Course map table

One row per lesson, in teaching order:

```
| Lesson | Title | Main topics | Builds on | Tested at | Priority |
```

"Main topics" is 3 to 5 concept names. "Tested at" is the lesson's `target.depth` as a word (Remember, Understand, Apply, Analyse, Evaluate, Create). "Priority" is `study.priority`.

### B3 Lesson cards

One card per lesson, in this layout:

```
### L05: <title>
**Objectives**
- <each objective, one line>

**Topics covered**
- <each concept name with a half-line description, sub-topics indented>

**Key formulas and methods**
- <names only>

**Noteworthy**
- Stressed by your lecturer: <emphasis items, one line each>
- Students find hard: <the top 2 or 3 difficult, tricky or forgettable items, one line each>
- From outside your notes: <one line if the lesson was supplemented or has an OPEN gap, otherwise omit>

**How it is assessed**
<question types, typical marks and command verbs from the lesson's provided questions, and the number of questions in the bank>
```

Keep each card compact. Name things and say in a few words why they matter. Do not explain them in full.

### B4 Study order and dependencies

1. **Dependency chain:** which lessons must come before which, from `prerequisites`, written as lines such as `L02 -> L04 -> L05`.
2. **Suggested study order:** the teaching order adjusted so prerequisites come first, with `study.time.weight` shown as a share of total study time.
3. **Where the course is heaviest:** the lessons with HIGH priority and why.

### B5 Breakdown check

All must be YES, otherwise go to B5a:

1. Every lesson in `lesson.index` (or in the named scope) has a row in the map and a card.
2. Every card has objectives, topics, noteworthy points and assessment.
3. Every objective in each lesson block appears on its card.
4. Nothing appears that is not in the memory.

### B5a Add what is missing

Add the missing row, card or card field from the memory, and remove anything that is not in the memory. Then return to B5.

### B6 Deliver

Print the header, map, cards and study order. If the course is long, stop at a lesson boundary, say which cards remain, and continue when the user replies "continue".

With the Study Time tools connected, call `record_activity` with `kind: breakdown` and the lessons covered (`memory-contract.md` section 9.3).

## Common mistakes

- Building the outline from file names or slide titles instead of the memory.
- Turning cards into full explanations. That is summarise and course-summary.
- Leaving out "Noteworthy". It is what makes this more than a syllabus.
- Dropping a lesson because its block is short.
- Running the breakdown while lessons are still PENDING.

## Study Time bundle

| Skill | Use it for |
|---|---|
| lesson-summary | a focused summary of one lesson, as soon as that lesson is planned |
| study-planner | builds the memory this skill reads. Always runs first. |
| summarise | a revision summary of one lesson or the course |
| course-summary | a detailed study guide with questions and answers |
| quiz-me | a quiz on one lesson |
| test-me | a full practice test, 20 questions by default |
| answer | an explanation of any single question |
| hone-skills | 10 harder questions beyond the lecture level |
| progress | your dashboard, weak points, quiz and test history, flashcards |

End the response with the **Next** and **Flow** lines described in `memory-contract.md` section 8.
