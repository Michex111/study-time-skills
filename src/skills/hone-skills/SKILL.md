---
name: hone-skills
description: Sets ten challenging questions that go beyond the level of the lectures and assignments, with full worked solutions. Use when wanting harder questions, a challenge, or practice beyond the lecture level for a course.
---

# hone-skills

Part of the **Study Time** bundle. Sets **10 harder questions** that take the user beyond the difficulty of their lectures and assignments, while staying anchored to the course's own objectives as recorded in the Study Time Memory.

## Attached files

| File | Open at | Holds |
|---|---|---|
| `memory-contract.md` | G1 | where the memory is, the gate, the key reference, the depth levels, the fixed STOP messages |
| `formatting.md` | every step that writes text for the user | heading sizes, paragraphs, indentation, equation layout, call-outs |
| `question-delivery.md` | H1, H3, H5, H6, H7 | weak points, question format, quiz window or chat, question-writing rules, marking |

## Rules that are never broken

1. Follow the flowchart node by node, in order. Never skip, merge or reorder nodes.
2. Pass the gate before writing any question. study-planner must have run, even though these questions go beyond the lecture level: the memory sets the baseline that "harder" is measured from.
3. No memory and no course materials means STOP-R: ask for the materials and end.
4. The memory is read-only. Research done by this skill is used in this response only and is never written into the memory.
5. Write 10 questions, unless the user explicitly asks for a different number.
6. Every question must be harder than the lesson's tested depth and still solvable with the course's concepts plus information stated in the question.
7. Never invent a source. If a question is adapted from an outside page, give the URL of a page actually opened.
8. Solutions stay hidden until the user attempts the questions or asks for them.

**Formatting.** Open `formatting.md` and follow it for everything the user reads: one title, headers and sub-headers for the three text sizes, short paragraphs, clean indentation, every formula and worked solution typeset as maths, and no memory codes in the text.

**Partly planned courses.** The course does not have to be fully planned. With no lesson named, work on the lessons planned so far and tell the user in one line which lessons are not included yet.

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> H0["H0 Read request: scope, format, number"]
    H0 --> G1{"G1 Study Time Memory found?"}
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
    G5 -- "Yes" --> H1["H1 Set the baseline and the stretch target"]
    H1 --> H2{"H2 Enough advanced patterns for this topic?"}
    H2 -- "No" --> H2A["H2a Research harder problems in approved advanced sources"]
    H2A --> H3["H3 Write 10 stretch questions with worked solutions"]
    H2 -- "Yes" --> H3
    H3 --> H4{"H4 Stretch check: all checks pass?"}
    H4 -- "No" --> H3
    H4 -- "Yes" --> H5{"H5 Quiz window usable for this format?"}
    H5 -- "Yes" --> H6A["H6a Deliver in the quiz window"]
    H5 -- "No" --> H6B["H6b Deliver in chat, numbered"]
    H6A --> H7["H7 Mark, record the attempt, give worked solutions, suggest next skills"]
    H6B --> H7
    H7 --> DONE(["End"])
```

## Step details

### H0 Read the request

- **Scope:** the lessons the user named. If none, every lesson planned so far.
- **Number of questions:** 10, unless the user explicitly gives another number.
- **Format:** MCQ unless the user asks for theory or mixed (`question-delivery.md` section 1). Tell the user once that they can say "theory" to get written problems.

### G1 to G5 The gate

Open `memory-contract.md`. Section 2 says where the memory can be, section 3 gives the gate in full, section 6 explains the keys, and section 9 says how to use the Study Time tools when they are connected. Before G1, check whether they are connected as section 9 says (some apps list them only after a tool search for `study-time`). If they are, do not read the memory file yourself; use them: `memory_validate` at G1, `memory_outline` at G4 and G5, and `memory_get` with the `hone` preset to load the memory. If the user asks about a different course than the one this chat already uses, send STOP-S (`memory-contract.md` section 3) and end. The gate in short:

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
caller: hone-skills
mode: STANDARD
scope: <whole course, or the lesson IDs needed>
focus: Establish exactly how deep the lectures and the provided questions go for each lesson (note depth, question depth, target depth), which concepts link across lessons, and what students find hardest, so that harder questions can be set from an accurate baseline.
Run every step of the study-planner flowchart with no steps skipped. When the memory for this scope is written, print the readiness summary only and return control to hone-skills.
```

### H1 Set the baseline and the stretch target

For each lesson in scope read `target.depth`, `score.question.depth.max`, the `prerequisites`, and the `difficult` and `tricky` items. If the Study Time tools are connected, also follow `question-delivery.md` section 7: at least 30% of the stretch questions build on the weak points in scope.

- **Baseline** = the lesson's `target.depth`.
- **Stretch depth** = baseline plus 1, up to level 6. Where the baseline is already 6, keep level 6 and raise the complexity with the stretch techniques instead.
- List the concept links across lessons (from `prerequisites` and shared concepts). These feed the integration questions.

### H2 Enough advanced patterns?

You have enough when you can name, for this topic, at least 4 of the stretch techniques in H3 with a concrete problem idea for each, using the memory's content. If not, go to H2a.

### H2a Research harder problems

Search for problems above the course level on the same objectives, in this order: exams and problem sets from more demanding courses on open courseware and university sites (for example `site:ocw.mit.edu <topic> exam`), end-of-chapter "challenge" problems in open textbooks, challenge and competition archives suited to the subject, and highly voted hard questions on the matching Stack Exchange site. Do not use homework-answer banks, document-upload sites, or pages you cannot open in full. Use what you find as patterns. Paraphrase, and record the URL for any question you adapt.

### H3 Write 10 stretch questions with worked solutions

Each question uses at least one stretch technique and is tagged with it:

| Tag | Technique |
|---|---|
| `depth+1` | the same objective, one depth level higher (apply becomes analyse, analyse becomes evaluate) |
| `integration` | needs two or more concepts, or two or more lessons, in one solution |
| `transfer` | the course method in a context the lectures never used |
| `edge-case` | boundary conditions, exceptions, where a formula or assumption stops holding |
| `reverse` | given the result, find the conditions or the input |
| `error-hunt` | find and fix the flaw in a given solution or argument |
| `multi-step` | a chain where each result feeds the next, with no signposting |
| `justify` | choose between methods and defend the choice |
| `design` | build or propose something that meets stated constraints |

Mix requirements for the set of 10:

1. At least 4 different techniques.
2. At least 3 `integration` questions when the scope has two or more lessons.
3. At least 3 questions built on the lessons' `difficult` or `tricky` items.
4. Every lesson in scope appears at least once when the scope has 10 lessons or fewer.
5. Order from least to most demanding.

Each question states any fact that is outside the course materials, so the challenge is the thinking and not a missing piece of knowledge. Follow `question-delivery.md` section 5 for wording. For MCQ, the wrong options are the results of plausible wrong reasoning paths.

For every question prepare a full worked solution: each step, why that step, the memory items it uses, and what makes this harder than the lecture level.

### H4 Stretch check

All must be YES, otherwise return to H3:

1. There are exactly 10 questions (or the number the user asked for).
2. Every question is above its lesson's baseline in level or in complexity, and the tag says how.
3. Every question can be solved with course concepts plus what the question states. You have solved each one in full.
4. The mix requirements are met.
5. No question copies a `question.P`, `question.X` or `question.D` line from the memory, and none repeats one used earlier in this conversation.
6. Any adapted question names the URL of a page actually opened.

### H5 Quiz window usable?

Decide with `question-delivery.md` section 2. MCQ and SHORT theory questions go in an interactive quiz artifact (the quiz window) when one can be created in this chat. LONG theory questions, or any format when the window cannot be created, go in chat.

### H6a Deliver in the quiz window

Follow `question-delivery.md` section 3.

### H6b Deliver in chat

Follow `question-delivery.md` section 4. Show each question's tag and lessons, for example `(L04 + L05, integration)`. Start with one line saying these go beyond the lecture level, so a lower score than usual is expected.

### H7 Mark and give worked solutions

Follow `question-delivery.md` section 6, and give the full worked solution for every question, right or wrong. With the tools connected, store the result with `record_attempt` (`memory-contract.md` section 9.3, `kind: hone`, with each question's `technique`). Group the results by technique so the user sees which kind of stretch they handle and which they do not. In **What to do next**, choose from: `/answer` to go deeper on one solution, `/summarise <lesson>` when a wrong answer traces back to a gap at the lecture level, `/test-me` to confirm the basics are secure, and `/hone-skills` again for a fresh set.

## Common mistakes

- Skipping study-planner because "these questions are beyond the notes anyway". The baseline comes from the memory.
- Making questions harder by using obscure facts the course never taught. Raise the thinking, and state any outside fact in the question.
- Re-using the question bank. Stretch questions are new.
- Ten questions of one kind. Use at least 4 techniques.
- Writing the research findings into the memory. This skill never writes to it.
- Setting a question you have not solved yourself.

## Study Time bundle

| Skill | Use it for |
|---|---|
| lesson-summary | a focused summary of one lesson, as soon as that lesson is planned |
| study-planner | builds the memory this skill reads. Always runs first. |
| test-me | a full practice test at the course's own level |
| quiz-me | a quiz on one named lesson |
| summarise | a summary to close gaps the stretch questions exposed |
| course-summary | a detailed study guide with questions and answers |
| breakdown | a syllabus-style map of the course |
| answer | an explanation of any single question |
| progress | your dashboard, weak points, quiz and test history, flashcards |

End the response with the **Next** and **Flow** lines described in `memory-contract.md` section 8.
