---
name: test-me
description: Creates a practice test from analysed course materials, matching the style and depth of the course's own questions, then marks it and reports weak areas. Use when asking to be tested, or wanting a practice test or mock exam on a course.
---

# test-me

Part of the **Study Time** bundle. Sets a practice test built on the Study Time Memory, at the structure and depth of the user's own assignments and practice questions, then marks it and shows where to improve.

## Attached files

| File | Open at | Holds |
|---|---|---|
| `memory-contract.md` | G1 | where the memory is, the gate, the key reference, the fixed STOP messages |
| `formatting.md` | every step that writes text for the user | heading sizes, paragraphs, indentation, equation layout, call-outs |
| `question-delivery.md` | T1, T2, T4, T5, T6 | weak points, question format, quiz window or chat, question-writing rules, marking |

## Rules that are never broken

1. Follow the flowchart node by node, in order. Never skip, merge or reorder nodes.
2. Pass the gate before writing any question. Never write a test from the raw course files or from general knowledge in place of the memory.
3. No memory and no course materials means STOP-R: ask for the materials and end.
4. The memory is read-only. Never edit it and never store test results in it.
5. Write exactly the number of questions requested. 20 when the user gives no number.
6. Every question and answer must be traceable to items in the memory. Nothing invented.
7. Answers stay hidden until the user attempts the test or asks for them.

**Formatting.** Open `formatting.md` and follow it for everything the user reads: one title, headers and sub-headers for the three text sizes, short paragraphs, clean indentation, every formula and worked solution typeset as maths, and no memory codes in the text.

**Partly planned courses.** The course does not have to be fully planned. With no lesson named, work on the lessons planned so far and tell the user in one line which lessons are not included yet.

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> T0["T0 Read request: number, scope, format"]
    T0 --> G1{"G1 Study Time Memory found?"}
    G1 -- "No" --> G2{"G2 Course materials present?"}
    G2 -- "No" --> STOPR["STOP-R Ask for materials and end"]
    G2 -- "Yes" --> G3["G3 Run study-planner with the TEST-READY brief, wait for the memory"]
    G1 -- "Yes" --> G4{"G4 Memory fresh? All course materials listed?"}
    G3 -- "Memory written" --> G4
    G3 -- "study-planner unavailable or failed twice" --> STOPP["STOP-P Ask user to run study-planner and end"]
    G4 -- "No" --> G3
    G4 -- "Yes" --> G5{"G5 Lessons in scope found and COMPLETE?"}
    G5 -- "Lesson not in course" --> STOPL["STOP-L Show lesson list and ask"]
    G5 -- "PENDING" --> G3
    G5 -- "Yes" --> T1["T1 Build the test blueprint"]
    T1 --> T2["T2 Write the questions and the answer key"]
    T2 --> T3{"T3 Test check: all checks pass?"}
    T3 -- "No" --> T2
    T3 -- "Yes" --> T4{"T4 Quiz window usable for this format?"}
    T4 -- "Yes" --> T5A["T5a Deliver in the quiz window"]
    T4 -- "No" --> T5B["T5b Deliver in chat, numbered"]
    T5A --> T6["T6 Mark, record the attempt, report results, suggest next skills"]
    T5B --> T6
    T6 --> DONE(["End"])
```

## Step details

### T0 Read the request

- **Number of questions (N):** the number the user gave. If none, N = 20.
- **Scope:** the lessons the user named. If none, every lesson planned so far.
- **Format:** MCQ unless the user asks for theory or mixed (`question-delivery.md` section 1).
- **Other wishes:** a time limit, a difficulty preference, one question at a time.

### G1 to G5 The gate

Open `memory-contract.md`. Section 2 says where the memory can be, section 3 gives the gate in full, section 6 explains the keys, and section 9 says how to use the Study Time tools when they are connected. Before G1, check whether they are connected as section 9 says (some apps list them only after a tool search for `study-time`). If they are, do not read the memory file yourself; use them: `memory_validate` at G1, `memory_outline` at G4 and G5, and `memory_get` with the `test` preset to load the memory (scope: the lessons in the test). If the user asks about a different course than the one this chat already uses, send STOP-S (`memory-contract.md` section 3) and end. The gate in short:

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

If G3 is needed, send study-planner this brief. It is used only when study-planner has to run. If the memory is already there and fresh, do not run study-planner.

```
STUDY-PLANNER BRIEF
caller: test-me
mode: TEST-READY
scope: <whole course, or the lesson IDs needed>
focus: Get the student ready to sit a test on this scope. Give extra weight to (1) the structure, mark allocation, command verbs and depth of the assignment, practice and past questions, (2) a question bank that covers every objective at the tested depth with answers and marking points, (3) the traps, common errors and easy-to-forget details that cost marks, (4) the time allowed per mark.
Run every step of the study-planner flowchart with no steps skipped. When the memory for this scope is written, print the readiness summary only and return control to test-me.
```

If you have to send STOP-P, add this line to it so the test-ready focus is not lost: "Tip: type **study-planner test-ready** so it prepares the memory for a test."

### T1 Build the test blueprint

Decide what each of the N questions will test before writing any of them. If the Study Time tools are connected, follow `question-delivery.md` section 7 first: at least 30% of the questions aim at the weak points in scope.

1. **Lessons:** share N across the lessons in scope in proportion to `study.time.weight`. Every lesson gets at least 1 question when N is at least the number of lessons. If N is smaller, take lessons in order of `study.priority` (HIGH first) and tell the user which lessons are not in this test.
2. **Objectives:** inside a lesson, no objective gets a second question until every objective has one.
3. **Depth:** match the mix in `course.assessment.depth.profile`. If it is `not stated`, use the levels of the lesson's provided questions. No question goes above the lesson's `target.depth`.
4. **Trouble spots:** at least a quarter of the questions (rounded up) exercise a `tricky`, `forgettable` or `difficult` item.
5. **Style:** follow `course.assessment.format` and the provided questions. Theory questions copy their parts, marks and command verbs. MCQ stems set the same kind of task the provided questions set (if they are calculations, the MCQ is a calculation with a choice of results).
6. **Sources:** use the question bank for patterns. At most half of the test may be bank questions used as they are, taking `question.X` and `question.D` before `question.P` because the user has already seen their own questions. The rest are new variants on the same objectives with changed values, context or angle.

### T2 Write the questions and the answer key

Follow `question-delivery.md` section 5. For every question keep, in the hidden answer key: the correct answer, the reason or working, marking points for theory, the lesson and objective, and the memory items it rests on.

### T3 Test check

All must be YES, otherwise return to T2:

1. The test has exactly N questions.
2. The lesson, objective, depth and trouble-spot shares match the blueprint.
3. Every answer has been worked out and confirmed against the memory.
4. No question repeats one already used in this conversation.
5. Every question is self-contained and uses the course's notation.

### T4 Quiz window usable?

Decide with `question-delivery.md` section 2. MCQ and SHORT theory questions go in an interactive quiz artifact (the quiz window) when one can be created in this chat. LONG theory questions, or any format when the window cannot be created, go in chat.

### T5a Deliver in the quiz window

Follow `question-delivery.md` section 3.

### T5b Deliver in chat

Follow `question-delivery.md` section 4. Start with one line: the number of questions, the lessons covered, and total marks. If the user gave a time limit, state it. Otherwise suggest one from `course.assessment.timing` when it is known.

### T6 Mark and report

Follow `question-delivery.md` section 6. With the tools connected, store the result with `record_attempt` (`memory-contract.md` section 9.3, `kind: test`) and use its reply for the weak-point line. In **What to do next**, choose from: `/summarise <lesson>` or `/quiz-me <lesson>` for each weak lesson, `/answer` for a question they want explained, `/course-summary` if several lessons are weak, and `/hone-skills` when the score is 80% or higher.

## Common mistakes

- Writing the test straight from the lecture files when no memory exists. The gate comes first.
- Using the TEST-READY brief when the memory is already there. The brief is only for G3.
- Producing 10 or 25 questions when 20 were due. Count them at T3.
- Printing answers under the questions. Answers wait for the attempt.
- Claiming the quiz window opened when it did not. Use the chat channel and say so in one line.
- Making every question a definition recall when the user's assignments are calculations.
- Leaving out the traps. A quarter of the test targets trouble spots.

## Study Time bundle

| Skill | Use it for |
|---|---|
| lesson-summary | a focused summary of one lesson, as soon as that lesson is planned |
| study-planner | builds the memory this skill reads. Always runs first. |
| quiz-me | a shorter quiz on one named lesson |
| hone-skills | 10 harder questions beyond the lecture level |
| summarise | a summary to revise before or after the test |
| course-summary | a detailed study guide with questions and answers |
| breakdown | a syllabus-style map of the course |
| answer | an explanation of any single question |
| progress | your dashboard, weak points, quiz and test history, flashcards |

End the response with the **Next** and **Flow** lines described in `memory-contract.md` section 8.
