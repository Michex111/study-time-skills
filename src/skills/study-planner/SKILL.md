---
name: study-planner
description: Builds a lesson by lesson study plan from course materials such as lecture notes, assignments and practice questions. Use when planning study for a course, going through lecture notes, or preparing for an exam.
---

# study-planner

Foundation skill of the **Study Time** bundle. It turns the user's course materials into the **Study Time Memory**, a structured lesson-by-lesson record that every other Study Time skill reads, and then carries out what the user asked for.

## Attached files

Open each file at the step that names it. Opening them is part of the procedure, not optional reading.

| File | Open at | Holds |
|---|---|---|
| `memory-schema.md` | P4, P14, P15 | the exact key-value format of the memory, the minimum content of a lesson, how to save |
| `balance-scoring.md` | P7, P8, P10, P11 | the depth scale, the scores, the thresholds, the research tiers |
| `research-protocol.md` | P6a, P9, P11 | how to research objectives, difficulty, supplements and similar questions |
| `approved-sources.md` | P6a, P9, P11 | the trusted site list, the do-not-use list, the vetting check |
| `formatting.md` | P16 | heading sizes, paragraphs, indentation, equation layout for the report and plan |

When the Study Time tools are connected (Claude Code or Claude Desktop with the Study Time plugin), also use them at the steps in the section **Study Time tools** below. Every step still works without them.

## Rules that are never broken

1. Follow the flowchart node by node, in order. Never skip, merge or reorder nodes, even when the material is short or the topic is familiar.
2. No course materials and no existing memory means stop and ask (STOP-A). A course name, a topic or a single question is not course material.
3. Read every resource of the lesson being planned from first line to last. Do not sample, skim, or work from headings and opening pages.
4. Online research is mandatory for every lesson (P9), even when the materials look complete.
5. Never invent a source, URL, quote, past question, objective or score. Record only pages actually opened. Label anything worked out without evidence as INFERRED.
6. Every decision node is decided by the rule written for it, using the scores. Not by impression.
7. Plan lesson by lesson. One run plans **one lesson**, in full, then stops and offers the next. The user moves on with **next** or **continue**. Planning the whole course is never required: the user may stop after any lesson and use the other Study Time skills on what is planned. Plan several lessons in one run only when the user names them or says **plan all**.
8. Do not show the memory blocks to the user unless they ask ("show memory"). Save them as `memory-schema.md` section 5 says.
9. The memory is separate from ordinary chat memory. Write Study Time findings only into the Study Time Memory blocks, never into saved info or personal memory.
10. Rewrite the memory only when (a) course material is analysed for the first time, (b) the user adds new course material, (c) lessons are still PENDING, or (d) the user explicitly asks for a rebuild. Otherwise leave it untouched.
11. When information is missing, ask the user. Do not guess.
12. One course per chat. A chat is working on a course from the first moment any of these is true: it was started in that course's folder, it has read, planned, quizzed, tested or summarised that course, or the user has been asking about that course. A dashboard of every course does not count. If this chat already works on another course, send STOP-S and end before reading any file of the new course: it needs its own chat. A `SESSION_COURSE_MISMATCH` error from a tool means the same.

> **STOP-S:** This chat is already working on **<the course in use here>**. To keep each chat's context small and focused, Study Time uses one chat per course. Please start a new chat for **<the other course>** and run study-planner there.

## Study Time tools

Use these when they are connected. To find out whether they are connected, look for tools whose names contain `study-time` and `memory_validate`. Some apps list tools only after a search: if you have a tool search (such as ToolSearch), search for `study-time memory_validate` before deciding. They are connected only if that finds them. Check once, at P0. If a call fails with an error not named here, carry on without the tools for this request and do not mention them to the user.

| Step | Tool | Use |
|---|---|---|
| P2 | `prep_course_folder` | When the course files are in a folder: extract them once into clean, ordered text with `[page N]` and `[slide N]` markers. Unchanged files are reused, so it is quick on later runs |
| P2 | `memory_validate`, `memory_outline` | Check an existing memory and see its lessons without reading the whole file. A `SESSION_COURSE_MISMATCH` error means STOP-S |
| P2a, P5 | `memory_get` | Read only the COURSE lines you compare (`scope: ["COURSE"]`, `parts: ["resources", "index"]`), and a lesson's block when rebuilding it (`preset: "planner"`, `scope: ["L05"]`) |
| P3, P5, P7 | the prep files | Read `.study-time/prep/manifest.json` for the inventory (type, lecture, pages, read status) and the `NN_<name>.txt` files in manifest order for the full read |
| P6a, P9, P11 | `web_gather` | Open the pages your web search found (`research-protocol.md` R0) |
| P15 | `memory_write_block`, `memory_patch` | Save only what changed (`memory-schema.md` section 5) |
| P16 | `record_activity` | `kind: plan_lesson`, `scope`: the lessons planned in this run |

## Flowchart

```mermaid
flowchart TD
    START(["Start"]) --> P0["P0 Capture request, scope, mode, caller"]
    P0 --> P1{"P1 Course materials or a memory present?"}
    P1 -- "No" --> STOPA["STOP-A Ask for materials and end"]
    P1 -- "Yes" --> P2{"P2 Study Time Memory exists?"}
    P2 -- "No" --> P3["P3 Inventory every resource and map it to lessons"]
    P2 -- "Yes" --> P2A{"P2a New material, PENDING lessons in scope, or rebuild asked?"}
    P2A -- "No" --> P16
    P2A -- "Yes" --> P3
    P3 --> P3A{"P3a Any lecture notes among them?"}
    P3A -- "No" --> STOPB["STOP-B Ask for notes or permission to go on"]
    STOPB -- "User says go on" --> P4
    P3A -- "Yes" --> P4["P4 Split into lessons, write COURSE block"]
    P4 --> P5["P5 Deep-read the next lesson in scope"]
    P5 --> P6{"P6 Objectives stated in the materials?"}
    P6 -- "Yes" --> P7["P7 Analyse every provided question"]
    P6 -- "No" --> P6A["P6a Research and derive objectives online"]
    P6A --> P7
    P7 --> P8["P8 Score note against questions, set verdicts"]
    P8 --> P9["P9 Mandatory online research: difficult, tricky, forgettable"]
    P9 --> P10{"P10 Research tier from the verdicts?"}
    P10 -- "Tier 1" --> P12["P12 Build the lesson question bank with answers"]
    P10 -- "Tier 2 or 3" --> P11["P11 Supplement from approved sources, then re-score"]
    P11 --> P11A{"P11a Gaps closed?"}
    P11A -- "Yes" --> P12
    P11A -- "No, after round 1" --> P11
    P11A -- "No, after round 2" --> P11B["P11b Record each gap as OPEN"]
    P11B --> P12
    P12 --> P13{"P13 Lesson audit: all checks pass?"}
    P13 -- "No" --> FIX["Return to the failed step, fix, audit again"]
    FIX --> P13
    P13 -- "Yes" --> P14["P14 Write the LESSON block"]
    P14 --> P14A{"P14a More lessons in scope?"}
    P14A -- "Yes, more lessons in this run" --> P5
    P14A -- "Only if the response is being cut off" --> CHK["CHECKPOINT Save, list remaining lessons, wait for continue"]
    CHK -- "User says continue" --> P5
    P14A -- "No" --> P15["P15 Finalise COURSE block and save the memory (tools: patch, write block)"]
    P15 --> P16["P16 Carry out the request and report"]
    P16 --> DONE(["End"])
```

## Step details

### P0 Capture the request

Record four things before anything else:

- **Request:** what the user wants done, in their words. If they gave only the skill name, the request is "Plan the next lesson."
- **Scope:** which lessons this run plans. Read it from the request, in this order:

  | The user said | Scope of this run |
  |---|---|
  | a lesson by number or topic ("lecture 4", "chapters 3 and 4") | those lessons |
  | **next** or **continue** | the next PENDING lesson in teaching order |
  | **plan all**, "the whole course", "everything" | every PENDING lesson, one after another |
  | nothing, and no memory exists yet | the first lesson in teaching order |
  | nothing, and a memory exists | the next PENDING lesson. If none is PENDING, no lesson: go on to carry out the request from the memory |
  | a brief from another Study Time skill | the scope line of the brief |

- **Mode:** `TEST-READY` if the request or a calling skill's brief says "test-ready", or the user mentions an upcoming test or exam. Otherwise `STANDARD`. Both modes run every step. TEST-READY raises the question-bank minimum at P12 and adds detail to the assessment profile at P7.
- **Caller:** the Study Time skill that started this run, if any. Control goes back to it at P16.

### P1 Course materials or a memory present?

Course materials are lecture notes, slides, handouts, textbook chapters, assignments, tutorials, practice questions, past papers, and a syllabus or course outline. They may be attached files, files in the working folder, project files, linked Drive files, or text pasted into the chat. Check the whole conversation and every file available to you.

If there are no course materials but a Study Time Memory is present (for example the user attached `study-time-memory.md` in a new chat), answer Yes and continue: the request will be carried out from the memory.

If there are no course materials and no memory, send STOP-A and end. Do not explain the topic from general knowledge and do not build a plan.

> **STOP-A:** I can't start Study Time yet because there are no course materials here. Please upload or add your **lecture notes**, plus your **assignments, practice questions and past papers** if you have them. Then run study-planner again.

### P2 Study Time Memory exists?

If the Study Time tools are connected and the course files are in a folder, run `prep_course_folder` on that folder first, then call `memory_validate` on the folder. A memory that is found but fails the check with `damaged: true` cannot be trusted: tell the user in one line which block is damaged, and rebuild that block in this run (P5 for a lesson; P4 for COURSE).

Look for blocks that start with `===== STUDY-TIME-MEMORY` in: files named `study-time-memory.md` (in the working folder, the project's files, or attached to the chat), this conversation, and earlier chats in this project if you can read them in full. For each block the highest REV is the current copy. A memory you cannot read in full does not count as existing.

### P2a Anything to do?

Compare the `resource.*` lines in the COURSE block with the materials present now.

- New or changed material: add it to the inventory (P3) and plan the lessons it touches that fall in this run's scope.
- A lesson in this run's scope is PENDING or RESEARCH-PENDING: plan it.
- The user explicitly asked to rebuild a lesson: plan it again.
- None of these: go straight to P16 and work from the existing memory. Do not rewrite any block.

If a lesson in scope is PENDING but its course files are not present in this chat, folder or project, it cannot be planned. Tell the user which files are needed and go to P16.

### P3 Inventory every resource and map it to lessons

Give each resource an ID (R01, R02, ...) and record its file name, type, the lessons it covers and its length. If `prep_course_folder` ran, start from its manifest: it already gives each file's type guess, lecture number, page or slide count and whether it could be read. Check each guess against the file's text before you record it. Open every file far enough to know what it is and which lessons it belongs to: its title, its headings, the topics of its questions. This is an index pass, so mark each file `read: INDEXED`. The full read of a file happens at P5 and P7, when a lesson it covers is planned, and its mark then changes to `read: FULL`.

If a file cannot be read (a scan with no text, a corrupt or locked file), record `read: FAILED`, do not guess its contents, and list it in the report so the user can replace it.

### P3a Any lecture notes?

If the materials contain questions but no lecture notes, slides or textbook chapters at all, send STOP-B and wait.

> **STOP-B:** I found questions but no lecture notes. Upload the notes for the best result, or reply **go on** and I will build each lesson from trusted online sources and label it as outside material.

On "go on", continue at P4. Every lesson will then score NSS 0 and take Tier 3.

### P4 Split into lessons and write the COURSE block

Open `memory-schema.md`. Use the course's own units (lecture, week, chapter, module). One file may hold several lessons and several files may belong to one lesson. Map each assignment, practice set and past paper to the lessons it covers. Write the COURSE block with `memory.status: IN-PROGRESS`, every lesson of the course listed, and every lesson not yet planned marked `PENDING`.

On later runs the lesson list already exists: keep it, and add lessons only when new material brings them.

### P5 Deep-read the lesson

Read in full every resource mapped to this lesson and mark it `read: FULL`. If `prep_course_folder` ran, read the prepared `NN_<name>.txt` files: they hold the same text, cleaned, with page and slide markers to cite. Read the lesson's notes from start to finish and extract into the memory keys: every heading and sub-topic (concepts), every definition, every formula with its symbols, units and conditions of use, every method as numbered steps, every worked example, what each figure and table shows, the lessons it builds on, and every emphasis signal (bold, underline, capitals, colour, a "note" or "important" box, repetition, an exam hint, a summary slide).

Completeness test: every heading in the note maps to at least one concept line.

### P6 Objectives stated?

Stated means an explicit list: "learning objectives", "learning outcomes", "aims", or "by the end of this lecture you will be able to". A syllabus that lists outcomes for this lesson also counts. If stated, copy them exactly with `origin: STATED` and tag each with a depth level. If not, go to P6a.

### P6a Research and derive objectives

Open `research-protocol.md` section R1 and `approved-sources.md`. Produce 3 to 7 objectives, each supported by the note or by a provided question, with `origin: RESEARCHED` or `DERIVED`.

### P7 Analyse every provided question

Read in full every assignment, practice set and past paper mapped to this lesson. Open `balance-scoring.md` sections 1 and 4. For every assignment, practice and past-paper question that belongs to this lesson record: the full text, type, marks, parts, command verb, depth level, objectives tested, the concepts, formulas and methods it needs, whether the note alone can answer it (FULL, PARTIAL or NONE), and its answer or solution outline. Use the provided solution when there is one. Otherwise work the answer out and mark it `WORKED-BY-PLANNER`.

Update the course assessment profile from what the questions show: formats, mark ranges, command verbs, depth mix, and in TEST-READY mode the time allowed per mark.

### P8 Score and set verdicts

Follow `balance-scoring.md` sections 2 to 5. Compute NSS, note depth, question depth (max and typical), depth gap, coverage, objective coverage and target depth. Set `verdict.note`, `verdict.balance` and `verdict.bank`. Write the working into the keys. List every gap as a `gap` line.

### P9 Mandatory online research

Follow `research-protocol.md` section R2, using `approved-sources.md`. Find what students find **difficult**, **tricky** and **easy to forget** in this lesson, from student discussions and from educators, examiners or research. Meet the minimums in R2. This step runs for every lesson with no exceptions. If web search is unavailable, follow R6: do not simulate it.

### P10 Research tier

Read the tier from `balance-scoring.md` section 6. Check Tier 3 first, then Tier 2, then Tier 1.

### P11 Supplement and re-score

Follow `research-protocol.md` sections R3 and R4. Bring in explanations, worked examples, articles, and similar-course questions (past questions, forum questions, discussions) from approved sources to close each gap. Then re-score with `balance-scoring.md` section 7.

### P11a Gaps closed?

Closed means coverage after is 85 or more, depth gap after is 0, and every objective has explanatory material. If not closed after round 1, run round 2 aimed only at what is still open, with different sources and search wording. If not closed after round 2, go to P11b.

### P11b Record OPEN gaps

Mark each remaining gap `status: OPEN`, note what was tried, and set `verdict.final: OPEN-GAP`. It will be reported to the user at P16.

### P12 Build the lesson question bank

Every objective needs at least **2** questions at the lesson's tested depth (**3** in TEST-READY mode), and every tricky item needs at least one question that exercises it. Fill the bank in this order:

1. **Provided (P):** the user's own questions from P7.
2. **External (X):** similar questions found at P9 and P11. If the bank is still short, search again with R4.
3. **Derived (D):** questions you write, modelled on the structure, marks and command verbs of the provided questions (on the external ones if none were provided).

Every question has an answer or solution outline with marking points. No bank question goes above the target depth.

### P13 Lesson audit

All nine checks must be YES. On any NO, go back to that step, fix it, and audit again.

1. Every heading of the note appears in a concept line (P5).
2. Every objective has a level and an origin (P6).
3. Every provided question for this lesson is recorded with every field filled (P7).
4. Scores show their working and the verdicts follow the thresholds (P8).
5. Difficulty research meets the minimums, and each finding has an opened URL or is labelled INFERRED (P9).
6. If Tier 2 or 3: every gap is CLOSED by a reference or marked OPEN (P11).
7. Every objective has its minimum number of questions with answers, and every tricky item is exercised (P12).
8. Every outside item has a reference line with a URL that was opened. Nothing is invented.
9. No schema key is missing or blank (`none`, `not stated` or `not found` where needed).

### P14 Write the LESSON block

Write the whole block in the format of `memory-schema.md`, REV plus 1. With the tools connected, save it straight away with `memory_write_block` (`memory-schema.md` section 5), so a run that is cut off later does not lose it. Set the lesson to `COMPLETE`, or `RESEARCH-PENDING` if the online research could not run.

### P14a More lessons in this run?

- The scope of this run has another lesson (the user named several, or said **plan all**): go to P5 for the next one, in the same response.
- Otherwise: go to P15. With the default scope of one lesson, this is always the path.

CHECKPOINT is for **plan all** and multi-lesson runs only, and only when the response is about to be cut off by the length limit. Finish the current lesson block, rewrite the COURSE block, save, and end with this line. On "continue", resume at P5.

  > **CHECKPOINT:** I ran out of room. Planned: Lessons 1 to 4 of 6. Still to do: Lessons 5 and 6. Reply **continue** and I will finish them.

### P15 Finalise and save

Rewrite the COURSE block: lesson index, course objectives, assessment profile, top difficulties, open gaps, the update reason and mode. Set `memory.status: COMPLETE` only when every lesson in the index is COMPLETE. Then follow the saving steps in `memory-schema.md` section 5.

With the tools connected, do not rewrite the COURSE block in full: `memory_write_block` has already kept `lesson.index`, `memory.status` and `memory.last.update` in step with the lesson blocks. Send the other COURSE lines that changed in this run (resources now `read: FULL`, course objectives, assessment profile, top difficulties, open gaps, `memory.last.update.reason`, `memory.last.mode`) in one `memory_patch` call on block `COURSE`. Write the COURSE block in full only on the first run (P4) or when the user asked for a rebuild.

### P16 Carry out the request and report

With the tools connected, first call `record_activity` with `kind: plan_lesson` and the lessons planned in this run as `scope` (skip it when no lesson was planned).

- **Called by another Study Time skill:** print only the readiness summary below and hand control back to that skill.

  ```
  Study Time memory ready. Lessons: <done> of <total>. Scope ready: <lesson IDs>.
  Verdicts: <n> balanced, <n> balanced after supplement, <n> open gap.
  Question bank: <n> questions. Top difficulties: <up to 3 item IDs with a few words each>.
  Open gaps or unread files: <list or none>.
  Returning to <skill name>.
  ```

- **Called by the user:** print the planner report, then carry out the request using only what is in the memory.

Planner report layout:

```
## Study Time: planner report
Course: <title> | Lessons analysed: <x> of <y> | Memory: <status>, COURSE rev <n>

| Lesson | Note (NSS) | Coverage | Depth gap | Final verdict | Tier | Bank | Priority |

### What I brought in from outside your notes
### What students find hardest
### Open gaps and what I need from you
### <The requested output, by default: Your study plan>
### Next
Flow: <nodes passed and the decision taken at each decision node>
```

The default output is a **lesson study plan** for the lesson just planned: what to master (the objectives), the order to study its ideas, the tricky and easy-to-forget points to drill, and which practice questions to attempt, with a suggested time. When several lessons are planned, order them by prerequisites, share time by `study.time.weight`, and put HIGH priority lessons first. If the user gave a date or a number of days, fit the plan to it. If they asked for something else, produce that instead, built from the memory in the same way.

Open `formatting.md` and follow it for the report and the plan: one title, headers and sub-headers, short paragraphs, display maths for formulas, no memory codes in the text.

End every user-facing report with a **Next** block in this form:

```
---
**Planned so far:** <lessons that are COMPLETE> of <total>.
**Next:** reply **next** to plan Lesson <n>: <title>. You can also stop here and use what is planned:
- lesson-summary or quiz-me on a planned lesson
- answer for a question on a planned lesson
- test-me, summarise, breakdown or hone-skills across the planned lessons
- course-summary once every lesson is planned (reply **plan all** to plan the rest in one go)
```

When every lesson is planned, replace the first two lines with "**All <total> lessons are planned.**" Show the skill names with the shortcut symbol the user has been using (`/`, `@` or `#`).

## Common mistakes

- Starting the analysis when there are no course materials. Send STOP-A.
- Reading only the first pages of a long file, or treating slide titles as the content.
- Skipping P9 because the note "looks complete". P9 is mandatory.
- Recording a search snippet or a remembered fact as a reference. Only opened pages count.
- Deciding the tier by feel. Use the thresholds in `balance-scoring.md`.
- Writing a lesson block with "..." or "same as above". Blocks are always complete.
- Planning the whole course when the user asked for one lesson, or did not say **plan all**.
- Refusing to go on to other skills because the course is only partly planned.
- Ending the report without the **next** prompt.
- Thinning lessons to fit them all in. Each lesson gets every step in full.
- Copying wording or values from the examples in `memory-schema.md`. Every value comes from this course.
- Printing the memory blocks in the reply when they could be saved to the memory file, or printing them in the middle of the report.
- Rewriting the memory when nothing new was added. Go to P16 instead.
- Presenting outside material as if the lecturer taught it. Supplements are always labelled.

## Extra commands

- **"show memory"**, **"export memory"** or **"consolidate memory":** follow `memory-schema.md` section 6. This is the only time the memory is shown in full by request.
- **"next"** or **"continue":** plan the next PENDING lesson.
- **"plan all":** plan every PENDING lesson in one run.
- **"rebuild <lesson>":** process that lesson again from P5 and write a new REV.

## Study Time bundle

| Skill | What it does with the memory |
|---|---|
| study-planner | builds and maintains the memory (this skill) |
| breakdown | syllabus-style map of the course |
| lesson-summary | summary of one lesson, usable as soon as that lesson is planned |
| summarise | summary across the planned lessons |
| course-summary | detailed guide to the whole course, one lecture per reply. Needs every lesson planned |
| quiz-me | quiz on one named lesson |
| test-me | full practice test, 20 questions by default |
| answer | answers a specific question from the course |
| hone-skills | 10 harder questions beyond the lecture level |
| progress | shows progress from the quizzes and tests (needs the Study Time tools); never writes the memory |
