# Study Time Memory: reader's contract

Shared by every Study Time skill except study-planner. It explains how to find the memory, how to pass the gate, and how to read the keys. Open it at the gate (G1) every time.

## 1. What the memory is

The Study Time Memory is the record that study-planner builds from the user's course materials and online research. It is made of blocks: one `COURSE` block and one block per lesson (`L01`, `L02`, ...). Every line is `key: value`.

```
===== STUDY-TIME-MEMORY | BLOCK: L05 | REV: 2 =====
L05.title: ...
===== END BLOCK: L05 =====
```

Rules for readers:

0. **Never show it.** Do not print or quote memory blocks to the user. Use their content, cite item IDs, and leave the blocks out of the reply. Only study-planner shows the memory, and only when the user asks.
1. **Read-only.** Only study-planner writes or changes the memory. This skill never edits a block, never adds a block, and never saves anything about the course into saved info or personal memory.
2. **Highest REV wins.** If a block appears more than once, use the copy with the highest REV and ignore the rest.
3. **In full or not at all.** A memory you cannot read in full is not a memory. Never rebuild memory content from recollection or from the raw course files. If it is missing, the gate sends you to study-planner.
4. **No codes in the reader's text.** Use the memory's content, and say where it comes from in words ("Lesson 5, the slope formula"). Never print item codes such as `L05.T2` in text the user reads. Codes may appear only in the Flow line.
5. **Nothing invented.** If the memory does not contain something, say so. Do not fill the space from general knowledge unless the skill's own steps allow outside material, and then label it as outside the course materials.

## 2. Where to look (G1)

Look in this order and stop at the first place that has the blocks:

1. A file whose name starts with `study-time-memory`: in the working folder, in the project's files, or attached to the chat.
2. Blocks printed earlier in this conversation.
3. Earlier chats in this project, if you can read the blocks there in full.

## 3. The gate (G1 to G5)

Every Study Time skill passes this gate before doing its own work.

| Node | Question or action | Outcome |
|---|---|---|
| G1 | Is a Study Time Memory found (section 2)? | Yes: go to G4. No: go to G2. |
| G2 | Are course materials present (lecture notes, slides, assignments, practice questions, past papers, syllabus) as attached files, files in the working folder or project, or pasted text? | No: send STOP-R and end. Yes: go to G3. |
| G3 | Run the **study-planner** skill with this skill's brief (section 5). Follow study-planner's own instructions in full. Wait until it has written the memory and handed control back. | Then go to G4. If study-planner cannot be used, send STOP-P and end. |
| G4 | Is the memory fresh? Compare the `resource.*` lines in the COURSE block with the course materials present now. | Any course material not listed: go to G3 (study-planner will update). All listed, or only the memory is present with no course files: go to G5. |
| G5 | Is the scope ready? Work out the scope with section 7, then check each lesson's `status` in `lesson.index`. | A named lesson that is not in the course: send STOP-L and end. A named lesson that is PENDING: go to G3 to plan that one lesson. No lesson named: the scope is every lesson that is COMPLETE, and if none is, go to G3 to plan the first lesson. course-summary alone needs every lesson COMPLETE and otherwise sends STOP-C. RESEARCH-PENDING passes, with one line telling the user its online research has not run yet. |

G3 may run at most twice for one request. If the memory is still not ready after the second run, send STOP-P.

study-planner plans one lesson per run. The course does not have to be fully planned: every skill except course-summary works on the lessons that are planned so far, and says in one line which lessons are not included yet.

### Fixed messages

> **STOP-R:** I can't do this yet because there are no course materials here. Please upload or add your **lecture notes**, plus your **assignments, practice questions and past papers** if you have them. Then ask me again.

> **STOP-P:** I need the **study-planner** skill to analyse your materials first, and I can't use it from here. Please make sure study-planner is turned on in your Skills settings, run it once on these materials, then ask me again.

> **STOP-L:** That lesson isn't in this course. The lessons I have are: <list `lesson.index` as "Lesson 5: title">. Which one do you want?

> **STOP-C:** A course summary needs the whole course planned. Planned so far: <COMPLETE lessons>. Still to plan: <PENDING lessons>. Reply **plan all** and I will plan the remaining lessons, then start the course summary. For a lesson that is already planned, you can use lesson-summary now.

## 4. Loading what you need

After the gate, load the COURSE block and the lesson blocks in scope. Read every line of those blocks, not a sample.

## 5. The brief passed to study-planner at G3

Send study-planner a brief in this form. Each skill fills in its own mode, scope and focus line.

```
STUDY-PLANNER BRIEF
caller: <this skill's name>
mode: <STANDARD or TEST-READY>
scope: <whole course, or the lesson IDs needed>
focus: <the skill's focus line>
Run every step of the study-planner flowchart with no steps skipped. When the memory for this scope is written, print the readiness summary only and return control to <this skill's name>.
```

## 6. Key reference

COURSE block:

| Key | Meaning |
|---|---|
| `memory.status` | IN-PROGRESS or COMPLETE |
| `course.title`, `course.code`, `course.level` | what the course is |
| `course.objective.COn` | course objectives with depth level |
| `course.assessment.format`, `.depth.profile`, `.command.verbs`, `.timing` | what assessments look like, from the user's own questions |
| `resource.Rnn` | every course file with its type and the lessons it covers |
| `lesson.index.Lnn` | every lesson: title, status, final verdict, bank size, priority |
| `course.difficulty.top.n` | the hardest items across the course |
| `course.gap.open.n` | gaps the planner could not close |

LESSON block (prefix `Lnn.`):

| Key | Meaning |
|---|---|
| `title`, `status`, `sources`, `prerequisites` | lesson basics |
| `objective.On` | objective, depth level, where it comes from |
| `concept.Cn`, `definition.DFn`, `formula.Fn`, `method.Mn`, `example.EXn` | the content of the note |
| `emphasis.En` | details the lecturer stressed |
| `question.Pn` | provided questions from the user's assignments, practice sets and past papers, with answers |
| `question.Xn` | external questions from comparable courses and forums, with URL and answers |
| `question.Dn` | questions derived by study-planner, with answers |
| `difficult.DTn`, `tricky.Tn`, `forgettable.FGn` | what students find hard, the traps, and the easy-to-forget details, each with a fix and evidence |
| `score.*`, `verdict.*`, `target.depth` | note sufficiency, coverage, depth gap, final verdict, the depth the lesson is tested at |
| `gap.Gn`, `supplement.Sn` | what the note lacked and the outside content that fills it |
| `reference.REFn` | every outside page used, with URL |
| `study.priority`, `study.time.weight` | how much attention the lesson needs |

"The question bank" of a lesson means all its `question.P`, `question.X` and `question.D` lines together.

Depth levels: 1 Remember, 2 Understand, 3 Apply, 4 Analyse, 5 Evaluate, 6 Create.

## 7. Working out which lesson the user means

- A number ("lecture 5", "week 5", "L5", "chapter 5") means the lesson with that number: `L05`.
- A topic name means the lesson whose title or concepts match it. If two or more lessons match, ask which one.
- "The last lecture" means the highest-numbered lesson. "The first three" means L01 to L03.
- No lesson named means every lesson that is planned (COMPLETE) so far, unless the skill says a lesson is required. Tell the user in one line which lessons are not planned yet and so are not included, and that **next** in study-planner plans the next one.

## 8. Formatting and closing lines

Format everything the user reads as `formatting.md` says.

End every response from a Study Time skill with:

1. **Next:** two or three other Study Time skills that fit what just happened, each with a few words on why. Show the names with the shortcut symbol the user has been using (`/`, `@` or `#`).
2. **Flow:** one short line listing the nodes passed and the decision taken at each decision node, for example `Flow: G1 found, G4 fresh, G5 ready, T1 20 MCQ, T3 pass, T4 chat`.
