---
name: answer
description: Answers a course question using analysed course materials, in the course's own notation and methods, with working shown and common mistakes flagged. Use when asking a question about a course, lecture, assignment, practice question or past paper.
---

# answer

Part of the **Study Time** bundle. Answers any question the user provides, grounded in the Study Time Memory: the way their lecturer teaches it, at the depth their assessments expect.

## Attached files

| File | Open at | Holds |
|---|---|---|
| `memory-contract.md` | G1 | where the memory is, the gate, the key reference, the depth levels, the fixed STOP messages |
| `formatting.md` | every step that writes text for the user | heading sizes, paragraphs, indentation, equation layout, call-outs |

## Rules that are never broken

1. Follow the flowchart node by node, in order. Never skip, merge or reorder nodes.
2. Pass the gate before answering. Never answer from general knowledge first and check the memory afterwards.
3. No memory and no course materials means STOP-R: ask for the materials and end.
4. The memory is read-only.
5. The course's version wins. Use the lecturer's notation, definitions, sign conventions and methods as recorded in the memory. Where outside sources differ, say so, and tell the user to follow their notes in assessments.
6. Anything not from the memory is labelled "outside your course materials" and, when researched, carries its source.
7. Nothing invented: no made-up sources, values or quotations. If the answer cannot be established, say what is missing.
8. Every answer is verified at A6 before it is delivered.

**Formatting.** Open `formatting.md` and follow it for everything the user reads: one title, headers and sub-headers for the three text sizes, short paragraphs, clean indentation, every formula and worked solution typeset as maths, and no memory codes in the text.

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> A0{"A0 Did the user provide a question?"}
    A0 -- "No" --> STOPN["STOP-N Ask for the question and end"]
    A0 -- "Yes" --> G1{"G1 Study Time Memory found?"}
    G1 -- "No" --> G2{"G2 Course materials present?"}
    G2 -- "No" --> STOPR["STOP-R Ask for materials and end"]
    G2 -- "Yes" --> G3["G3 Run study-planner with the brief, wait for the memory"]
    G1 -- "Yes" --> G4{"G4 Memory fresh? All course materials listed?"}
    G3 -- "Memory written" --> G4
    G3 -- "study-planner unavailable or failed twice" --> STOPP["STOP-P Ask user to run study-planner and end"]
    G4 -- "No" --> G3
    G4 -- "Yes" --> A1["A1 Map the question to lessons, objectives and memory items"]
    A1 --> G5{"G5 Mapped lessons COMPLETE?"}
    G5 -- "PENDING" --> G3
    G5 -- "Yes, or no lesson matches" --> A2{"A2 Class of question?"}
    A2 -- "IN-COURSE" --> A4["A4 Compose the answer from the memory"]
    A2 -- "RELATED" --> A3["A3 Research the missing part in approved sources"]
    A3 --> A4
    A2 -- "OUTSIDE" --> A5["A5 Say it is outside the course, give a short labelled answer"]
    A4 --> A6{"A6 Verification: all checks pass?"}
    A6 -- "No" --> A4
    A6 -- "Yes" --> A7["A7 Deliver with sources and next skills, record the activity"]
    A5 --> A7
    A7 --> DONE(["End"])
```

## Step details

### A0 Did the user provide a question?

A question may be typed, pasted, or shown in an image or file, and may be a reference to one in the materials ("assignment 2, question 3"). If there is none, send STOP-N and end.

> **STOP-N:** What question would you like answered? Paste it, attach it, or point me to it (for example "assignment 2, question 3").

If the wording could mean two different things, ask one clarifying question before going on. If several questions are given, run A1 to A6 for each and number the answers.

### G1 to G4 The gate

Open `memory-contract.md`. Section 2 says where the memory can be, section 3 gives the gate in full, section 6 explains the keys, and section 9 says how to use the Study Time tools when they are connected. Before G1, check whether they are connected as section 9 says (some apps list them only after a tool search for `study-time`). If they are, do not read the memory file yourself; use them: `memory_validate` at G1, `memory_outline` at G4 and G5, and `memory_get` with the `answer` preset to load the memory for the lessons the question maps to. If the user asks about a different course than the one this chat already uses, send STOP-S (`memory-contract.md` section 3) and end. The gate in short:

| Node | Question or action | If yes | If no |
|---|---|---|---|
| G1 | Is a Study Time Memory found? It is made of blocks that start with `===== STUDY-TIME-MEMORY`, in a file named `study-time-memory.md` (in the working folder, the project's files, or attached to the chat), in this chat, or in an earlier chat of this project that can be read in full. | go to G4 | go to G2 |
| G2 | Are course materials present? Lecture notes, slides, assignments, practice questions, past papers or a syllabus, as attached files, files in the working folder or project, or pasted text. | go to G3 | send STOP-R and end |
| G3 | Run the study-planner skill in full with the brief below and wait until it has written the memory. Did it write the memory? | go to G4 | if study-planner cannot be used, or after two failed runs, send STOP-P and end |
| G4 | Is every course material present now listed in the memory's `resource.*` lines? (If only the memory is present and no course files, the answer is yes.) | go to A1 | go to G3 so study-planner updates the memory |

> **STOP-R:** I can't do this yet because there are no course materials here. Please upload or add your **lecture notes**, plus your **assignments, practice questions and past papers** if you have them. Then ask me again.

> **STOP-P:** I need the **study-planner** skill to analyse your materials first, and I can't use it from here. Please make sure study-planner is turned on in your Skills settings, run it once on these materials, then ask me again.

If G3 is needed, send study-planner this brief:

```
STUDY-PLANNER BRIEF
caller: answer
mode: STANDARD
scope: <the lesson IDs the question belongs to, or whole course if that is not yet known>
focus: Capture the concepts, definitions, formulas, methods, worked examples and notation of the lessons this question draws on, the provided questions with their answers, and the traps students fall into, so the question can be answered the way the course teaches it.
Run every step of the study-planner flowchart with no steps skipped. When the memory for this scope is written, print the readiness summary only and return control to answer.
```

### A1 Map the question

Read the COURSE block and find where the question belongs. With the Study Time tools connected, call `memory_search` with the question first: its hits name the lessons and items to load with `memory_get`, so only those lessons are read.

1. If it is one of the user's own questions, find its `question.P` line.
2. Otherwise match its topic, terms and command verb to lesson titles, objectives and concepts.
3. List the lessons, the objectives, and the memory items it needs (concepts, formulas, methods, examples), and any `tricky`, `forgettable` or `difficult` item it touches.
4. Note the question's type, marks and command verb, and the depth level it asks for.

### G5 Mapped lessons COMPLETE?

If any mapped lesson is PENDING, go to G3 naming those lessons. If no lesson matches at all, continue to A2.

### A2 Class of question

| Class | Rule |
|---|---|
| IN-COURSE | every item the answer needs is in the memory (note content or supplements) |
| RELATED | the question belongs to a lesson or objective of the course, but the memory lacks part of what the answer needs |
| OUTSIDE | the question matches no lesson, objective or concept of the course |

### A3 Research the missing part (RELATED only)

Find only what is missing. Search open courseware, open textbooks and official or professional sources first, and never homework-answer banks or document-upload sites. Open the page before using it. With the Study Time tools connected, read the pages you found with `web_gather` (pass the URLs and a few keywords from the question): it returns only the relevant sections, refuses sites on the do-not-use list, and gives the page title and URL. Keep the result separate, labelled "outside your course materials", with the page title and URL.

### A4 Compose the answer

Build the answer in this layout:

```
**Answer**
<the direct answer first: the result, the conclusion or the key statement>

**Working / explanation**
<For calculations: every step in order, with the formula named, values substituted, units carried. For written answers: the points in the order a marker would expect, to the number of marks. For "explain" and "why" questions: the reasoning, in the course's terms.>

**Watch out**
<any trap from the memory that this question touches, and how the answer avoids it. Omit if none.>

**Where this comes from**
<the lesson and the part of it this rests on, in words, for example "Lesson 5, boundary work method, slide 14". Outside sources named with links, labelled.>
```

Match the depth to the question: a 2-mark "state" question gets two lines, a 10-mark "analyse" question gets the full structure. Follow the style of the answers recorded for similar provided questions. Use the method the lecturer taught, even when a shorter one exists. Mention the shorter one afterwards, labelled as outside the notes, only when it helps.

### A5 Outside the course

Tell the user in one line that the question is not covered by their course materials or by what study-planner found. Then give a short answer from general knowledge under the label "outside your course materials", and offer to go deeper if they want. Do not present it as part of the course.

### A6 Verification

All must be YES, otherwise return to A4:

1. Every part of the question is answered.
2. Every definition, formula and value agrees with the memory.
3. Calculations have been re-worked a second time, and units and signs are checked.
4. The depth and length fit the marks and the command verb.
5. Any difference between the lecture note and outside sources is stated.
6. Outside material is labelled and has a source that was opened.

### A7 Deliver

Print the answer. With the Study Time tools connected, call `record_activity` with `kind: answer` and the mapped lessons (`memory-contract.md` section 9.3). In **Next**, offer what fits: `/quiz-me <lesson>` to practise this lesson, `/summarise <lesson>` to revise it, `/test-me` for a broader check, or `/hone-skills` if the user handled a hard question easily.

## Common mistakes

- Answering from general knowledge and ignoring the lecturer's method or notation.
- Skipping the gate because the question "looks easy".
- Giving a bare final answer with no working.
- Writing a page for a 2-mark question.
- Quietly mixing outside facts into a course answer.
- Refusing an OUTSIDE question. Answer briefly and label it.
- Editing the memory to add the new question. This skill never writes to it.

## Study Time bundle

| Skill | Use it for |
|---|---|
| lesson-summary | a focused summary of one lesson, as soon as that lesson is planned |
| study-planner | builds the memory this skill reads. Always runs first. |
| summarise | a revision summary of the lesson the question came from |
| course-summary | a detailed study guide with questions and answers |
| quiz-me | more questions on one lesson |
| test-me | a full practice test, 20 questions by default |
| breakdown | a syllabus-style map of the course |
| hone-skills | 10 harder questions beyond the lecture level |
| progress | your dashboard, weak points, quiz and test history, flashcards |

End the response with the **Next** and **Flow** lines described in `memory-contract.md` section 8.
