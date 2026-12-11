---
name: quiz-me
description: Runs a focused quiz on one named lesson from analysed course materials, covering its objectives, emphasised details and common mistakes, then gives feedback. Use when asking to be quizzed on a specific lecture, week, chapter or lesson.
---

# quiz-me

Part of the **Study Time** bundle. Quizzes the user on **one lesson** in depth, using the Study Time Memory. Where test-me samples the whole course, quiz-me works through a single lesson: every objective, every emphasised detail, every known trap.

## Attached files

| File | Open at | Holds |
|---|---|---|
| `memory-contract.md` | G1 | where the memory is, the gate, the key reference, the fixed STOP messages |
| `formatting.md` | every step that writes text for the user | heading sizes, paragraphs, indentation, equation layout, call-outs |
| `question-delivery.md` | Q2, Q3, Q5, Q6, Q7 | weak points, question format, quiz window or chat, question-writing rules, marking |

## Rules that are never broken

1. Follow the flowchart node by node, in order. Never skip, merge or reorder nodes.
2. The user must name the lesson. If they have not, ask (STOP-Q) and end. Never pick a lesson for them and never fall back to the whole course.
3. Pass the gate before writing any question. Never write a quiz from the raw course files or from general knowledge in place of the memory.
4. No memory and no course materials means STOP-R: ask for the materials and end.
5. The memory is read-only. Never edit it and never store quiz results in it. With the Study Time tools connected, results are stored in the Study Time database with `record_attempt` (Q7).
6. One lesson per quiz. Every question and answer must be traceable to that lesson's block.
7. Answers stay hidden until the user attempts the quiz or asks for them.

**Formatting.** Open `formatting.md` and follow it for everything the user reads: one title, headers and sub-headers for the three text sizes, short paragraphs, clean indentation, every formula and worked solution typeset as maths, and no memory codes in the text.

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> Q0["Q0 Read request: lesson, number, format"]
    Q0 --> Q1{"Q1 Did the user name a lesson?"}
    Q1 -- "No" --> STOPQ["STOP-Q Ask which lesson and end"]
    Q1 -- "Yes" --> G1{"G1 Study Time Memory found?"}
    G1 -- "No" --> G2{"G2 Course materials present?"}
    G2 -- "No" --> STOPR["STOP-R Ask for materials and end"]
    G2 -- "Yes" --> G3["G3 Run study-planner with the brief, wait for the memory"]
    G1 -- "Yes" --> G4{"G4 Memory fresh? All course materials listed?"}
    G3 -- "Memory written" --> G4
    G3 -- "study-planner unavailable or failed twice" --> STOPP["STOP-P Ask user to run study-planner and end"]
    G4 -- "No" --> G3
    G4 -- "Yes" --> G5{"G5 Named lesson found and COMPLETE?"}
    G5 -- "Lesson not in course" --> STOPL["STOP-L Show lesson list and ask"]
    G5 -- "PENDING" --> G3
    G5 -- "Yes" --> Q2["Q2 Plan the quiz for this lesson"]
    Q2 --> Q3["Q3 Write the questions and the answer key"]
    Q3 --> Q4{"Q4 Quiz check: all checks pass?"}
    Q4 -- "No" --> Q3
    Q4 -- "Yes" --> Q5{"Q5 Quiz window usable for this format?"}
    Q5 -- "Yes" --> Q6A["Q6a Deliver in the quiz window"]
    Q5 -- "No" --> Q6B["Q6b Deliver in chat, numbered"]
    Q6A --> Q7["Q7 Mark, record the attempt, give feedback per objective, suggest next skills"]
    Q6B --> Q7
    Q7 --> DONE(["End"])
```

## Step details

### Q0 Read the request

- **Lesson:** the one lesson the user named, by number or by topic.
- **Number of questions (N):** the number the user gave. If none, N = 10.
- **Format:** MCQ unless the user asks for theory or mixed (`question-delivery.md` section 1).

### Q1 Did the user name a lesson?

A lesson is named when the request contains a lecture, week, chapter or lesson number, or a topic that can be matched to one lesson. "Quiz me", "quiz me on the course" and "quiz me on everything" do not name a lesson.

If no lesson is named, send STOP-Q and end. If a Study Time Memory is already visible, list its lessons in the message. Do not run study-planner just to build the list.

> **STOP-Q:** Which lesson should I quiz you on? quiz-me works on one lesson at a time. <If a memory is visible: "Your lessons are: L01: title, L02: title, ...">. For a test across the whole course, use test-me.

If the user names several lessons, quiz the first one now and tell them the others are queued: "Next up: L06. Say **next quiz** when you are ready."

### G1 to G5 The gate

Open `memory-contract.md`. Section 2 says where the memory can be, section 3 gives the gate in full, section 6 explains the keys, and section 9 says how to use the Study Time tools when they are connected. Before G1, check whether they are connected as section 9 says (some apps list them only after a tool search for `study-time`). If they are, do not read the memory file yourself; use them: `memory_validate` at G1, `memory_outline` at G4 and G5, and `memory_get` with the `quiz` preset to load the memory (scope: the named lesson). If the user asks about a different course than the one this chat already uses, send STOP-S (`memory-contract.md` section 3) and end. The gate in short:

| Node | Question or action | If yes | If no |
|---|---|---|---|
| G1 | Is a Study Time Memory found? It is made of blocks that start with `===== STUDY-TIME-MEMORY`, in a file named `study-time-memory.md` (in the working folder, the project's files, or attached to the chat), in this chat, or in an earlier chat of this project that can be read in full. | go to G4 | go to G2 |
| G2 | Are course materials present? Lecture notes, slides, assignments, practice questions, past papers or a syllabus, as attached files, files in the working folder or project, or pasted text. | go to G3 | send STOP-R and end |
| G3 | Run the study-planner skill in full with the brief below and wait until it has written the memory. Did it write the memory? | go to G4 | if study-planner cannot be used, or after two failed runs, send STOP-P and end |
| G4 | Is every course material present now listed in the memory's `resource.*` lines? (If only the memory is present and no course files, the answer is yes.) | go to G5 | go to G3 so study-planner updates the memory |
| G5 | Is the named lesson in `lesson.index` with status COMPLETE? | the gate is passed | lesson not in the course: send STOP-L and end. Lesson PENDING: go to G3 to plan that one lesson |

A lesson marked RESEARCH-PENDING passes G5, with one line telling the user that its online research has not run yet.

> **STOP-R:** I can't do this yet because there are no course materials here. Please upload or add your **lecture notes**, plus your **assignments, practice questions and past papers** if you have them. Then ask me again.

> **STOP-P:** I need the **study-planner** skill to analyse your materials first, and I can't use it from here. Please make sure study-planner is turned on in your Skills settings, run it once on these materials, then ask me again.

> **STOP-L:** That lesson isn't in this course. The lessons I have are: <list `lesson.index` as "L05: title">. Which one do you want?

If G3 is needed, send study-planner this brief:

```
STUDY-PLANNER BRIEF
caller: quiz-me
mode: TEST-READY
scope: <the lesson ID>
focus: Prepare this one lesson for a detailed quiz. Give extra weight to every objective, every emphasised detail, and the traps and easy-to-forget points of this lesson, with a question bank that covers each of them.
Run every step of the study-planner flowchart with no steps skipped. When the memory for this scope is written, print the readiness summary only and return control to quiz-me.
```

### Q2 Plan the quiz

From the lesson block, list what must be covered and assign the N questions. If the Study Time tools are connected, first follow `question-delivery.md` section 7: at least 30% of the questions aim at this lesson's weak points.

1. Every `objective` gets at least one question. If N is smaller than the number of objectives, take the objectives with the highest levels and tell the user which were left out.
2. Every `tricky` item, then every `forgettable` item, then every `emphasis` item gets a question, as far as N allows.
3. Remaining questions go to `difficult` items and to the concepts, formulas and methods that the provided questions lean on most.
4. Order the questions from recall up to the lesson's `target.depth`. No question goes above `target.depth`.
5. Follow the style of the lesson's provided questions (types, marks, command verbs).

### Q3 Write the questions and the answer key

Follow `question-delivery.md` section 5. Use the lesson's question bank for patterns, and write new variants where a bank question has already been used in this conversation. For every question keep, in the hidden answer key: the correct answer, the reason or working, the objective, and the memory items it rests on.

### Q4 Quiz check

All must be YES, otherwise return to Q3:

1. The quiz has exactly N questions, all from the named lesson.
2. The coverage planned at Q2 is met.
3. Every answer has been worked out and confirmed against the lesson block.
4. No question repeats one already used in this conversation.
5. Every question is self-contained and uses the course's notation.

### Q5 Quiz window usable?

Decide with `question-delivery.md` section 2. MCQ and SHORT theory questions go in an interactive quiz artifact (the quiz window) when one can be created in this chat. LONG theory questions, or any format when the window cannot be created, go in chat.

### Q6a Deliver in the quiz window

Follow `question-delivery.md` section 3.

### Q6b Deliver in chat

Follow `question-delivery.md` section 4. Start with one line naming the lesson and the number of questions.

### Q7 Mark and give feedback

Follow `question-delivery.md` section 6, with the results table grouped by objective. With the tools connected, store the result with `record_attempt` (`memory-contract.md` section 9.3, `kind: quiz`) and use its reply for the weak-point line. For each objective say whether it is secure (all correct), shaky (some wrong) or not yet learned (all wrong), and name the memory items to revisit. In **What to do next**, choose from: `/summarise <this lesson>` to revise it, `/answer` for a question they want explained, `/quiz-me <this lesson>` again for a fresh set, `/test-me` when the lesson is secure, and `/hone-skills <this lesson>` when the score is 80% or higher.

## Common mistakes

- Starting a quiz on "the whole course" or on a lesson you chose yourself. Ask with STOP-Q.
- Writing the quiz straight from the lecture file when no memory exists. The gate comes first.
- Pulling questions from other lessons. One lesson per quiz.
- Skipping the lesson's traps and emphasised details. They are the point of this quiz.
- Printing answers under the questions.
- Claiming the quiz window opened when it did not. Use the chat channel and say so in one line.

## Study Time bundle

| Skill | Use it for |
|---|---|
| lesson-summary | a focused summary of one lesson, as soon as that lesson is planned |
| study-planner | builds the memory this skill reads. Always runs first. |
| test-me | a full practice test across the course, 20 questions by default |
| hone-skills | 10 harder questions beyond the lecture level |
| summarise | a summary of this lesson to revise from |
| course-summary | a detailed study guide with questions and answers |
| breakdown | a syllabus-style map of the course |
| answer | an explanation of any single question |
| progress | your dashboard, weak points, quiz and test history, flashcards |

End the response with the **Next** and **Flow** lines described in `memory-contract.md` section 8.
