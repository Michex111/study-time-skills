---
name: course-summary
description: Writes a detailed study guide for a whole course from analysed course materials, with full explanations, important details, common student difficulties, and questions with answers. Use when asking for a course summary, complete study guide or revision pack.
---

# course-summary

Part of the **Study Time** bundle. Writes the **detailed** study guide for the whole course, **one lecture per reply**. The user reads a lecture, then says **next** for the following one. It needs every lesson of the course to be planned first.

## Attached files

| File | Open at | Holds |
|---|---|---|
| `memory-contract.md` | G1 | where the memory is, the gate, the key reference, the fixed STOP messages |
| `formatting.md` | C2, C3, C6 | heading sizes, paragraphs, indentation, equation layout, call-outs |

## Rules that are never broken

1. Follow the flowchart node by node, in order. Never skip, merge or reorder nodes.
2. Pass the gate before writing. Never write the guide from the raw course files or from general knowledge in place of the memory.
3. No memory and no course materials means STOP-R: ask for the materials and end.
4. The whole course must be planned. If any lesson is not yet planned, send STOP-C and end. Do not write a partial course summary.
5. One lecture per reply. Never put two lectures in one reply, and never thin a lecture to make it shorter.
6. Every lecture section contains all four required parts: the lesson explained, important details, what students find difficult, and questions with answers.
7. Follow `formatting.md` exactly. No memory codes in the text the user reads.
8. The memory is read-only. Content from outside the lecture note is labelled "outside your notes" with its source. Nothing invented.

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> C0["C0 Read request: start, next, or a named lecture"]
    C0 --> G1{"G1 Study Time Memory found?"}
    G1 -- "No" --> G2{"G2 Course materials present?"}
    G2 -- "No" --> STOPR["STOP-R Ask for materials and end"]
    G2 -- "Yes" --> G3["G3 Run study-planner with the brief, wait for the memory"]
    G1 -- "Yes" --> G4{"G4 Memory fresh? All course materials listed?"}
    G3 -- "Memory written" --> G4
    G3 -- "study-planner unavailable or failed twice" --> STOPP["STOP-P Ask user to run study-planner and end"]
    G4 -- "No" --> G3
    G4 -- "Yes" --> G5{"G5 Every lesson of the course COMPLETE?"}
    G5 -- "No" --> STOPC["STOP-C List unplanned lessons, offer plan all, end"]
    G5 -- "Yes" --> C1{"C1 Which part is due?"}
    C1 -- "Start" --> C2["C2 Write the course overview"]
    C2 --> C3["C3 Write one lecture section in full"]
    C1 -- "A lecture" --> C3
    C1 -- "After the last lecture" --> C6["C6 Write the cross-course section"]
    C3 --> C4{"C4 Lecture check: all checks pass?"}
    C4 -- "No" --> C3
    C4 -- "Yes" --> C5["C5 Close with the next prompt and stop"]
    C6 --> C7{"C7 Final check: all checks pass?"}
    C7 -- "No" --> C6
    C7 -- "Yes" --> C8["C8 Close with the coverage line"]
    C5 --> DONE(["End"])
    C8 --> DONE
```

## Step details

### C0 Read the request

Work out which of these the user sent:

- **A fresh request** ("course summary", the skill name): start at the first lecture.
- **"next"** or **"continue"**: the lecture after the last one delivered in this conversation.
- **A named lecture** ("lecture 4", "go back to chapter 3"): that lecture.
- **"previous"** or **"again"**: the lecture before, or the same one again.

### G1 to G5 The gate

Open `memory-contract.md`. Section 2 says where the memory can be, section 3 gives the gate in full, section 6 explains the keys, and section 9 says how to use the Study Time tools when they are connected. Before G1, check whether they are connected as section 9 says (some apps list them only after a tool search for `study-time`). If they are, do not read the memory file yourself; use them: `memory_validate` at G1, `memory_outline` at G4 and G5, and `memory_get` with the `course-summary` preset to load the memory, one lecture per call. If the user asks about a different course than the one this chat already uses, send STOP-S (`memory-contract.md` section 3) and end. The gate in short:

| Node | Question or action | If yes | If no |
|---|---|---|---|
| G1 | Is a Study Time Memory found? It is made of blocks that start with `===== STUDY-TIME-MEMORY`, in a file named `study-time-memory.md` (in the working folder, the project's files, or attached to the chat), in this chat, or in an earlier chat of this project that can be read in full. | go to G4 | go to G2 |
| G2 | Are course materials present? Lecture notes, slides, assignments, practice questions, past papers or a syllabus, as attached files, files in the working folder or project, or pasted text. | go to G3 | send STOP-R and end |
| G3 | Run the study-planner skill in full with the brief below and wait until it has written the memory. Did it write the memory? | go to G4 | if study-planner cannot be used, or after two failed runs, send STOP-P and end |
| G4 | Is every course material present now listed in the memory's `resource.*` lines? (If only the memory is present and no course files, the answer is yes.) | go to G5 | go to G3 so study-planner updates the memory |
| G5 | Is every lesson in `lesson.index` COMPLETE? | the gate is passed | send STOP-C and end |

> **STOP-R:** I can't do this yet because there are no course materials here. Please upload or add your **lecture notes**, plus your **assignments, practice questions and past papers** if you have them. Then ask me again.

> **STOP-P:** I need the **study-planner** skill to analyse your materials first, and I can't use it from here. Please make sure study-planner is turned on in your Skills settings, run it once on these materials, then ask me again.

> **STOP-C:** A course summary needs the whole course planned. Planned so far: <lessons that are COMPLETE>. Still to plan: <lessons that are PENDING>. Reply **plan all** and I will plan the remaining lessons, then start the course summary. For a lesson that is already planned, you can use lesson-summary now.

If the user replies **plan all**, go to G3 with this brief, then continue from G4:

```
STUDY-PLANNER BRIEF
caller: course-summary
mode: STANDARD
scope: all PENDING lessons
focus: Capture every lesson in full: all concepts, definitions, formulas, methods, worked examples and emphasised details, every provided question with its answer, and researched evidence of what students find difficult, tricky and easy to forget.
Run every step of the study-planner flowchart with no steps skipped. When the memory for this scope is written, print the readiness summary only and return control to course-summary.
```

### C1 Which part is due?

- Nothing delivered yet in this conversation: **Start** (overview, then the first lecture, in one reply).
- A lecture is due (the next one, or the one the user named): **A lecture**.
- The last lecture has been delivered and the user says "next": **After the last lecture**.

### C2 Course overview

Short, at the top of the first reply only. From the COURSE block: the course title and level, the course objectives, how the course is assessed, a one-line list of the lectures in order, and which lectures need the most attention and why.

### C3 One lecture section

Open `formatting.md` and follow it. Write the lecture in this layout. All four numbered parts are required.

```
# Course summary: <course title>
Lecture <n> of <total>

## Lecture <n>: <title>

**By the end you should be able to:**
- <each objective, one line>

**Builds on:** <earlier lectures, in words>

### 1. The lesson explained
<Every concept in the lesson block, in teaching order. One sub-topic at a time: a bold lead-in naming it, then short paragraphs saying what it is, why it matters and how it connects to the idea before. Every definition. Every formula as display maths with its symbols defined underneath and the conditions for using it. Every method as numbered steps. Every worked example walked through line by line.>

### 2. Important details
<Every emphasised item as an "Important" call-out, with why it matters and how it shows up in questions.>

### 3. What students find difficult
<Every difficult item as a short paragraph with a bold lead-in: what it is, why it goes wrong, how to handle it. Every tricky item as a "Trap / Avoid it" call-out. Every easy-to-forget item as a "Don't forget" call-out. Name the source in words where the finding was researched.>

### 4. Questions and answers
<Every provided question with its full answer: numbered working for calculations, the points a marker expects for written answers. Then at least 2 more questions per objective from the question bank, with full answers. Lay each one out as formatting.md section 7 shows.>

### From outside your notes
<Content brought in from outside the lecture note, with its source. State any gap that is still open. Leave this sub-header out if there is nothing.>
```

### C4 Lecture check

All must be YES, otherwise return to C3:

1. Every concept, definition, formula, method and example of the lesson block is in part 1.
2. Every emphasised item is in part 2, and every difficult, tricky and forgettable item is in part 3.
3. Every provided question is in part 4 with a full answer, and every objective has at least 2 further questions with answers.
4. The reply contains exactly one lecture.
5. The formatting follows `formatting.md`: one title, headers and sub-headers in order, short paragraphs, display maths for formulas, no memory codes, no table wider than three columns.

### C5 Close with the next prompt

End the reply with these lines and stop. Do not start the next lecture.

```
---
**Lecture <n> of <total> done.** Reply **next** for Lecture <n+1>: <title>, or name any lecture to jump to it.
```

With the Study Time tools connected, call `record_activity` with `kind: course_summary` and the lecture just written as `scope` (`memory-contract.md` section 9.3).

After the last lecture the line is: "**All <total> lectures done.** Reply **next** for the cross-course wrap-up: how the lectures connect, the formula sheet and the final checklist."

### C6 Cross-course section

Delivered alone, after the last lecture. Follow `formatting.md`.

1. **How the lectures connect:** the chain of prerequisites and the ideas that recur.
2. **Easily confused pairs:** look-alike concepts, formulas or methods from different lectures, side by side, with how to tell them apart.
3. **Key formulas and terms:** one consolidated sheet for the whole course, formulas as display maths.
4. **The course's hardest points:** the top difficulties with their fixes.
5. **Final checklist:** one line per objective, phrased as "I can ...".
6. **References:** every outside source used, grouped by lecture, named with links.

### C7 Final check

All must be YES, otherwise return to C6:

1. All six parts are present.
2. Every gap still open in the memory is stated plainly.
3. Nothing appears that is not in the memory, apart from wording and connecting explanation.
4. The formatting follows `formatting.md`.

### C8 Close

```
Coverage: <n> lectures, <n> questions answered, <n> difficulty findings, <n> outside sources. Open gaps: <list or none>.
```

## Common mistakes

- Delivering two or more lectures in one reply, or the whole course at once.
- Starting when some lessons are still unplanned. Send STOP-C.
- Forgetting the "next" line, so the user does not know how to go on.
- A wall of text: long paragraphs, formulas typed as plain text, memory codes in brackets.
- Leaving out the questions and answers, or giving questions without answers.
- Describing difficulties in general terms instead of using the researched findings in the memory.

## Study Time bundle

| Skill | Use it for |
|---|---|
| study-planner | builds the memory this skill reads, one lesson at a time. Always runs first. |
| lesson-summary | a focused summary of one lesson, as soon as that lesson is planned |
| summarise | a tighter revision summary across the planned lessons |
| breakdown | a syllabus-style map of the course |
| quiz-me | a quiz on one lesson |
| test-me | a practice test, 20 questions by default |
| answer | an explanation of any single question |
| hone-skills | 10 harder questions beyond the lecture level |
| progress | your dashboard, weak points, quiz and test history, flashcards |

End each reply with the **Flow** line described in `memory-contract.md` section 8, after the next prompt.
