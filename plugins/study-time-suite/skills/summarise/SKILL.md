---
name: summarise
description: Writes a revision summary of one lesson or a whole course from analysed course materials, including tricky points and details that are easy to forget. Use when asking to summarise or recap a lecture, lesson or course, or wanting revision notes.
---

# summarise

Part of the **Study Time** bundle. Writes a summary that is tested against the question bank in the Study Time Memory: when the user has learned the summary, they can answer every question study-planner collected and derived for that scope, and they know the traps.

## Attached files

| File | Open at | Holds |
|---|---|---|
| `memory-contract.md` | G1 | where the memory is, the gate, the key reference, the fixed STOP messages |
| `formatting.md` | every step that writes text for the user | heading sizes, paragraphs, indentation, equation layout, call-outs |

## Rules that are never broken

1. Follow the flowchart node by node, in order. Never skip, merge or reorder nodes.
2. Pass the gate before writing. Never summarise straight from the raw course files or from general knowledge in place of the memory.
3. No memory and no course materials means STOP-R: ask for the materials and end.
4. The memory is read-only.
5. No lesson named means every lesson planned so far, lesson by lesson. Do not ask which lesson. For a single lesson, lesson-summary does the same job.
6. The summary is finished only when the two checks (S3 and S4) pass. Length follows from the checks, not from a word target.
7. Content from outside the lecture note (`supplement` lines) is included where a question needs it and is always labelled "outside your notes".
8. Nothing invented. If the memory lacks something a question needs, say so in the coverage line instead of filling it in.

**Formatting.** Open `formatting.md` and follow it for everything the user reads: one title, headers and sub-headers for the three text sizes, short paragraphs, clean indentation, every formula and worked solution typeset as maths, and no memory codes in the text.

**Partly planned courses.** The course does not have to be fully planned. With no lesson named, work on the lessons planned so far and tell the user in one line which lessons are not included yet.

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> S0["S0 Read request: which lessons?"]
    S0 --> G1{"G1 Study Time Memory found?"}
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
    G5 -- "Yes" --> S1["S1 Build the question checklist for the scope"]
    S1 --> S2["S2 Draft the summary, lesson by lesson"]
    S2 --> S3{"S3 Can every checklist question be answered from the summary?"}
    S3 -- "No" --> S3A["S3a Add what the unanswered questions need"]
    S3A --> S3
    S3 -- "Yes" --> S4{"S4 Every tricky, forgettable, difficult and emphasised item included?"}
    S4 -- "No" --> S4A["S4a Add the missing items"]
    S4A --> S4
    S4 -- "Yes" --> S5["S5 Deliver with the coverage line, record the activity"]
    S5 --> DONE(["End"])
```

## Step details

### S0 Read the request

Scope is the lesson or lessons the user named (`memory-contract.md` section 7). If none is named, the scope is every lesson planned so far.

### G1 to G5 The gate

Open `memory-contract.md`. Section 2 says where the memory can be, section 3 gives the gate in full, section 6 explains the keys, and section 9 says how to use the Study Time tools when they are connected. Before G1, check whether they are connected as section 9 says (some apps list them only after a tool search for `study-time`). If they are, do not read the memory file yourself; use them: `memory_validate` at G1, `memory_outline` at G4 and G5, and `memory_get` with the `summary` preset to load the memory. If the user asks about a different course than the one this chat already uses, send STOP-S (`memory-contract.md` section 3) and end. The gate in short:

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

If G3 is needed, send study-planner this brief:

```
STUDY-PLANNER BRIEF
caller: summarise
mode: STANDARD
scope: <whole course, or the lesson IDs needed>
focus: Capture every concept, definition, formula, method and emphasised detail of each lesson, a question bank that covers every objective, and what students find tricky or easy to forget, so a summary can prepare the student for every question.
Run every step of the study-planner flowchart with no steps skipped. When the memory for this scope is written, print the readiness summary only and return control to summarise.
```

### S1 Build the question checklist

For each lesson in scope list every question ID in its bank (`question.P`, `question.X`, `question.D`) with the items it `needs`. This is the checklist the summary will be tested against. Keep it for S3.

### S2 Draft the summary

Write each lesson under these headings, in this order:

```
## L05: <title>
**You should be able to:** <the objectives, one line each>

### Core ideas
<each concept explained in plain, exact language, in the order that builds understanding>

### Definitions and formulas
<each with symbols, units and conditions of use>

### Methods, step by step
<each method as numbered steps, with one compact worked example where the memory has one>

### What your lecturer stressed
<the emphasis items>

### Watch out
<tricky items as "Trap: ... / Avoid it by: ...", difficult items with the fix, forgettable items with the memory hook>

### From outside your notes
<supplement content that the questions need, each with its source. Omit this heading if there is none.>

### You can now answer
<the question IDs this lesson's summary prepares the user for>
```

Writing rules: explain, do not only list. Keep the lecturer's notation and terms. Leave out nothing a question needs, and add nothing that no objective or question needs.

For a whole-course summary, add a short opening section (course objectives and how the course is assessed, from the COURSE block) and a closing section (links between lessons and the top difficulties from `course.difficulty.top`).

### S3 Can every checklist question be answered?

Go through the checklist question by question. A question passes when the summary contains every concept, formula, method and fact needed to reach its recorded answer. For each one that fails, go to S3a.

### S3a Add what the unanswered questions need

Add the missing concept, formula, method or fact to the section where it belongs, with its memory ID. Then return to S3 and check that question again.

### S4 Every trouble spot included?

Confirm that every `tricky`, `forgettable`, `difficult` and `emphasis` line of each lesson in scope appears in the summary. For each one that is missing, go to S4a.

### S4a Add the missing items

Add each missing item to **Watch out** or **What your lecturer stressed**, with its fix or memory hook. Then return to S4.

### S5 Deliver

Print the summary. If it will not fit in one response, stop at a lesson boundary, say which lessons remain, and continue when the user replies "continue". Never shorten later lessons to make them fit.

Finish with the coverage line:

```
Coverage: prepares you for <x> of <x> questions in the bank (<lesson IDs>). Trouble spots included: <n>. Open gaps: <list from the memory, or none>.
```

If any question could not be covered because the memory itself has an OPEN gap, say which question and which gap.

With the Study Time tools connected, call `record_activity` with `kind: summarise` and the lessons covered (`memory-contract.md` section 9.3).

## Common mistakes

- Summarising the raw lecture file instead of working from the memory.
- Asking the user which lesson when none was named. No lesson named means the whole course.
- A list of headings with no explanation. The user must be able to answer questions from this.
- Skipping S3 and S4. The checks are what make the summary complete.
- Dropping the traps to save space.
- Presenting outside material as if it were in the lecture note.
- Thinning the last lessons of a long course to finish in one response.

## Study Time bundle

| Skill | Use it for |
|---|---|
| lesson-summary | a focused summary of one lesson, as soon as that lesson is planned |
| study-planner | builds the memory this skill reads. Always runs first. |
| course-summary | a longer study guide for the whole course, with questions and full answers |
| breakdown | a syllabus-style map of the course |
| quiz-me | a quiz on one lesson after revising it |
| test-me | a full practice test, 20 questions by default |
| answer | an explanation of any single question |
| hone-skills | 10 harder questions beyond the lecture level |
| progress | your dashboard, weak points, quiz and test history, flashcards |

End the response with the **Next** and **Flow** lines described in `memory-contract.md` section 8.
