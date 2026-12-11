---
name: lesson-summary
description: Writes a focused revision summary of one lesson or chapter from analysed course materials, including tricky points and details that are easy to forget. Use when asking to summarise a specific lecture, chapter or lesson.
---

# lesson-summary

Part of the **Study Time** bundle. Summarises **one lesson** (a lecture, week or chapter). It only needs that one lesson to be planned, so it can be used straight after study-planner has planned the first lesson. The summary is tested against the lesson's question bank: when the user has learned it, they can answer every question study-planner collected for that lesson.

## Attached files

| File | Open at | Holds |
|---|---|---|
| `memory-contract.md` | G1 | where the memory is, the gate, the key reference, the fixed STOP messages |
| `formatting.md` | S2, S5 | heading sizes, paragraphs, indentation, equation layout, call-outs |

## Rules that are never broken

1. Follow the flowchart node by node, in order. Never skip, merge or reorder nodes.
2. One lesson per summary. Only that lesson has to be planned. Never require the rest of the course.
3. Pass the gate before writing. Never summarise straight from the raw course files or from general knowledge in place of the memory.
4. No memory and no course materials means STOP-R: ask for the materials and end.
5. The summary is finished only when the two checks (S3 and S4) pass. Length follows from the checks, not from a word target.
6. Follow `formatting.md` exactly. No memory codes in the text the user reads.
7. The memory is read-only. Content from outside the lecture note is labelled "outside your notes". Nothing invented.

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> S0["S0 Read request: which lesson?"]
    S0 --> G1{"G1 Study Time Memory found?"}
    G1 -- "No" --> G2{"G2 Course materials present?"}
    G2 -- "No" --> STOPR["STOP-R Ask for materials and end"]
    G2 -- "Yes" --> G3["G3 Run study-planner for this one lesson, wait for the memory"]
    G1 -- "Yes" --> G4{"G4 Memory fresh? All course materials listed?"}
    G3 -- "Memory written" --> G4
    G3 -- "study-planner unavailable or failed twice" --> STOPP["STOP-P Ask user to run study-planner and end"]
    G4 -- "No" --> G3
    G4 -- "Yes" --> S1{"S1 Which lesson is meant?"}
    S1 -- "Cannot tell" --> STOPQ["STOP-Q Show lesson list and ask"]
    S1 -- "Lesson identified" --> G5{"G5 That lesson found and COMPLETE?"}
    G5 -- "Lesson not in course" --> STOPL["STOP-L Show lesson list and ask"]
    G5 -- "PENDING" --> G3
    G5 -- "Yes" --> S2["S2 Draft the summary"]
    S2 --> S3{"S3 Can every question in the lesson's bank be answered from it?"}
    S3 -- "No" --> S3A["S3a Add what the unanswered questions need"]
    S3A --> S3
    S3 -- "Yes" --> S4{"S4 Every tricky, forgettable, difficult and emphasised item included?"}
    S4 -- "No" --> S4A["S4a Add the missing items"]
    S4A --> S4
    S4 -- "Yes" --> S5["S5 Deliver with the coverage line and next prompt, record the activity"]
    S5 --> DONE(["End"])
```

## Step details

### S0 Read the request

Note the lesson the user named, by number or by topic, if any. "next" means the lesson after the last one summarised in this conversation.

### G1 to G5 The gate

Open `memory-contract.md`. Section 2 says where the memory can be, section 3 gives the gate in full, section 6 explains the keys, and section 9 says how to use the Study Time tools when they are connected. Before G1, check whether they are connected as section 9 says (some apps list them only after a tool search for `study-time`). If they are, do not read the memory file yourself; use them: `memory_validate` at G1, `memory_outline` at G4 and G5, and `memory_get` with the `summary` preset to load the memory (scope: the one lesson). If the user asks about a different course than the one this chat already uses, send STOP-S (`memory-contract.md` section 3) and end. The gate in short:

| Node | Question or action | If yes | If no |
|---|---|---|---|
| G1 | Is a Study Time Memory found? It is made of blocks that start with `===== STUDY-TIME-MEMORY`, in a file named `study-time-memory.md` (in the working folder, the project's files, or attached to the chat), in this chat, or in an earlier chat of this project that can be read in full. | go to G4 | go to G2 |
| G2 | Are course materials present? Lecture notes, slides, assignments, practice questions, past papers or a syllabus, as attached files, files in the working folder or project, or pasted text. | go to G3 | send STOP-R and end |
| G3 | Run the study-planner skill for this one lesson with the brief below and wait until it has written the memory. Did it write the memory? | go to G4 | if study-planner cannot be used, or after two failed runs, send STOP-P and end |
| G4 | Is every course material present now listed in the memory's `resource.*` lines? (If only the memory is present and no course files, the answer is yes.) | go to S1 | go to G3 so study-planner updates the memory |
| G5 | Is the lesson in `lesson.index` with status COMPLETE? | the gate is passed | lesson not in the course: send STOP-L and end. Lesson PENDING: go to G3 to plan that one lesson |

> **STOP-R:** I can't do this yet because there are no course materials here. Please upload or add your **lecture notes**, plus your **assignments, practice questions and past papers** if you have them. Then ask me again.

> **STOP-P:** I need the **study-planner** skill to analyse your materials first, and I can't use it from here. Please make sure study-planner is turned on in your Skills settings, run it once on these materials, then ask me again.

> **STOP-L:** That lesson isn't in this course. The lessons I have are: <list `lesson.index` as "Lesson 5: title">. Which one do you want?

If G3 is needed, send study-planner this brief:

```
STUDY-PLANNER BRIEF
caller: lesson-summary
mode: STANDARD
scope: <the one lesson ID, or "first lesson" if no memory exists and no lesson was named>
focus: Capture every concept, definition, formula, method and emphasised detail of this lesson, a question bank that covers every objective, and what students find tricky or easy to forget, so a summary can prepare the student for every question on it.
Plan this one lesson only. Run every step of the study-planner flowchart with no steps skipped. When the memory for this lesson is written, print the readiness summary only and return control to lesson-summary.
```

### S1 Which lesson is meant?

1. The user named a lesson: use it (`memory-contract.md` section 7).
2. No lesson named and exactly one lesson is COMPLETE: use that one.
3. No lesson named and "next" was said: the lesson after the last one summarised.
4. Otherwise send STOP-Q and end.

> **STOP-Q:** Which lesson should I summarise? Planned and ready: <COMPLETE lessons>. Not planned yet: <PENDING lessons> (I will plan one first if you pick it).

### S2 Draft the summary

Open `formatting.md` and follow it. Use this layout:

```
# Lesson summary: <lesson title>

**By the end you should be able to:**
- <each objective, one line>

## Core ideas
<Each concept under its own sub-header or bold lead-in, explained in short paragraphs, in the order that builds understanding.>

## Definitions and formulas
<Each definition on its own line with the term in bold. Each formula as display maths, its symbols defined underneath with units, and when it may be used.>

## Methods, step by step
<Each method as numbered steps, with one compact worked example where the memory has one, set out line by line.>

## What your lecturer stressed
<"Important" call-outs.>

## Watch out
<"Trap / Avoid it" call-outs for tricky items, short paragraphs with the fix for difficult items, "Don't forget" call-outs for easy-to-forget items.>

## From outside your notes
<Outside content that the questions need, each with its source. Leave this header out if there is none.>

## Check yourself
<Three to five quick questions drawn from the lesson's question bank, without answers, so the user can test the summary.>
```

Explain, do not only list. Keep the lecturer's notation and terms. Leave out nothing a question needs, and add nothing that no objective or question needs.

### S3 Can every question be answered?

List every question in the lesson's bank with the items it needs. A question passes when the summary contains every concept, formula, method and fact needed to reach its recorded answer. For each one that fails, go to S3a.

### S3a Add what the unanswered questions need

Add the missing concept, formula, method or fact to the section where it belongs. Then return to S3 and check that question again.

### S4 Every trouble spot included?

Confirm that every tricky, forgettable, difficult and emphasised item of the lesson appears in the summary. For each one that is missing, go to S4a.

### S4a Add the missing items

Add each missing item to **Watch out** or **What your lecturer stressed**, with its fix or memory hook. Then return to S4.

### S5 Deliver

Print the summary, then close with:

```
---
Coverage: prepares you for <x> of <x> questions on this lesson. Trouble spots included: <n>. Open gaps: <list or none>.
**Next:** <two or three fitting options, for example quiz-me on this lesson, lesson-summary for the next lesson, or study-planner next to plan the next lesson>
```

With the Study Time tools connected, call `record_activity` with `kind: lesson_summary` and the lesson (`memory-contract.md` section 9.3).

## Common mistakes

- Refusing because the rest of the course is not planned. This skill needs one lesson only.
- Summarising the raw lecture file instead of working from the memory.
- A list of headings with no explanation.
- Formulas typed as plain text, long paragraphs, memory codes in brackets.
- Skipping S3 and S4, or dropping the traps to save space.
- Presenting outside material as if it were in the lecture note.

## Study Time bundle

| Skill | Use it for |
|---|---|
| study-planner | builds the memory this skill reads, one lesson at a time. Always runs first. |
| summarise | a revision summary across several planned lessons |
| course-summary | the detailed guide to the whole course, one lecture per reply |
| breakdown | a syllabus-style map of the course |
| quiz-me | a quiz on this lesson after revising it |
| test-me | a practice test, 20 questions by default |
| answer | an explanation of any single question |
| hone-skills | 10 harder questions beyond the lecture level |
| progress | your dashboard, weak points, quiz and test history, flashcards |

End the response with the **Flow** line described in `memory-contract.md` section 8.
