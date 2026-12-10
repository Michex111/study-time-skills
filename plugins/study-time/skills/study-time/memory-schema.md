# Study Time Memory: schema v1

The Study Time Memory is the single record that every Study Time skill reads. Only study-planner writes it. It is kept apart from ordinary chat memory: never copy its contents into Claude's memory feature or other saved memories, and never mix unrelated chat details into it.

The memory is made of **blocks**: one `COURSE` block and one block per lesson (`L01`, `L02`, ...). Every line inside a block is `key: value`, so any skill can pull out one lesson, or one item inside a lesson, by its key.

## 1. Block rules

1. Every block starts and ends with these two lines. Copy them exactly and change only the block name and the number.

   ```
   ===== STUDY-TIME-MEMORY | BLOCK: L05 | REV: 1 =====
   ===== END BLOCK: L05 =====
   ```

2. `REV` starts at 1 and goes up by 1 each time that block is rewritten. For any block, the copy with the highest REV is the current one. Older copies are ignored and never edited.
3. Always write a whole block. Never write part of a block, and never write "...", "unchanged", "as before" or "see above" in place of content.
4. One key per line. Inside a value, separate the parts with ` :: ` and separate labelled fields with ` | `.
5. Never leave a key out and never leave a value blank. Write `none` when nothing exists, `not stated` when the material does not say, and `not found` when you searched and found nothing.
6. Item IDs are permanent. When a block is rewritten, existing items keep their IDs and new items take the next free number.
7. Lesson IDs follow the lecturer's own numbering: Lecture 5 or Week 5 is `L05`. If the materials have no numbering, number the lessons in teaching order.
8. Do not show the memory to the user unless they ask for it. Section 5 says where it is kept.
9. The templates below are examples of the format only. Never copy their values or wording into a real block. Every value must come from this course's materials and research.
10. Refer to any item by its full ID, lesson first: `L05.T2` is tricky item 2 of lesson 5.

## 2. COURSE block template

```
===== STUDY-TIME-MEMORY | BLOCK: COURSE | REV: 1 =====
memory.schema: study-time/1
memory.status: IN-PROGRESS
memory.last.update: 2026-11-12
memory.last.update.reason: first analysis
memory.last.mode: STANDARD
course.title: Thermodynamics I
course.code: MECH 2100
course.level: Year 2 undergraduate
course.institution: not stated
course.objectives.origin: STATED
course.objective.CO1: Apply the first law to closed and open systems | level: 3
course.objective.CO2: Analyse simple power and refrigeration cycles | level: 4
course.assessment.format: 2 assignments (structured calculation, 20 marks each) + final exam (6 structured questions, answer 4)
course.assessment.depth.profile: L1 10% | L2 15% | L3 45% | L4 30% | L5 0% | L6 0%
course.assessment.command.verbs: calculate, determine, sketch, derive, explain
course.assessment.timing: about 1.5 minutes per mark, from the past paper header
resource.R01: file: Lecture05_FirstLaw.pdf | type: LECTURE-NOTE | covers: L05 | length: 24 slides | read: FULL | note: none
resource.R02: file: Assignment2.pdf | type: ASSIGNMENT | covers: L04, L05 | length: 5 questions | read: FULL | note: no solutions provided
lesson.index.L04: title: Properties of pure substances | status: PENDING | rev: 0 | note: not scored | final: not scored | tier: not set | bank: 0 | priority: not set
lesson.index.L05: title: First law for closed systems | status: COMPLETE | rev: 1 | note: THIN | final: BALANCED-AFTER-SUPPLEMENT | tier: 3 | bank: 14 | priority: HIGH
course.difficulty.top.1: L05.T1 :: sign convention for work
course.gap.open.1: none
course.reference.G1: Introduction to Thermodynamics course outline | url: <full URL of the page> | site: example.edu | list: VETTED | used.for: course objectives | opened: YES
===== END BLOCK: COURSE =====
```

Field notes for the COURSE block:

| Key | Allowed values and meaning |
|---|---|
| `memory.status` | `IN-PROGRESS` while any lesson in the index is PENDING or RESEARCH-PENDING. `COMPLETE` when every lesson is COMPLETE. |
| `memory.last.update.reason` | `first analysis`, `continued: L04-L06`, `new material: <file name>`, or `rebuild requested by user`. |
| `memory.last.mode` | `STANDARD` or `TEST-READY`. |
| `course.objectives.origin` | `STATED` (copied from the materials), `RESEARCHED` (from outside sources), `DERIVED` (worked out from the lesson objectives). |
| `course.assessment.*` | Built from the assignments, practice questions and past papers. Write `not stated` when the materials give no evidence. |
| `resource.Rnn` | One line for every resource. `type`: LECTURE-NOTE, SLIDES, ASSIGNMENT, PRACTICE, PAST-PAPER, SYLLABUS, TEXTBOOK, SOLUTIONS, OTHER. `read`: INDEXED (identified and mapped to lessons, not yet read in full), FULL (read in full when its lesson was planned) or FAILED. |
| `lesson.index.Lnn` | One line for every lesson. `status`: PENDING, COMPLETE, RESEARCH-PENDING. `rev`: the REV of that lesson's current block (0 if not written). `bank`: number of questions in its question bank. |
| `course.difficulty.top.n` | Up to 5 pointers to the hardest items across the course. |
| `course.gap.open.n` | Pointers to gaps still OPEN after supplementing, or `none`. |
| `course.reference.Gn` | Sources used for course-level facts. Same fields as a lesson reference. |

## 3. LESSON block template

The example below is shortened: it shows one or two lines for each key group. A real block has one line for every objective, concept, definition, formula, method, example, question and finding in the lesson.

```
===== STUDY-TIME-MEMORY | BLOCK: L05 | REV: 1 =====
L05.title: First law for closed systems
L05.status: COMPLETE
L05.sources: R01 slides 1-24 :: R02 Q3-Q5
L05.prerequisites: L03, L04
L05.objectives.origin: STATED
L05.objective.O1: State the first law for a closed system | level: 1 | evidence: R01 slide 2
L05.objective.O2: Calculate boundary work for common processes | level: 3 | evidence: R01 slide 2
L05.concept.C1: Internal energy :: energy stored in a system at the molecular level, a property that depends only on state :: source: R01 slide 5 | objectives: O1
L05.definition.DF1: Closed system :: fixed mass, energy can cross the boundary, mass cannot :: source: R01 slide 3
L05.formula.F1: First law, closed system :: Q - W = dU + dKE + dPE :: Q heat in (kJ), W work out (kJ) :: use when: fixed mass, sign convention heat in positive and work out positive :: source: R01 slide 7
L05.method.M1: Boundary work for a polytropic process :: 1) identify n 2) find end states 3) W = (P2V2 - P1V1)/(1 - n) :: use when: PV^n constant and n is not 1 :: source: R01 slide 14
L05.example.EX1: Piston-cylinder isothermal expansion :: shows W = P1V1 ln(V2/V1), result 55.5 kJ :: source: R01 slide 12
L05.emphasis.E1: Work is a path function, not a property :: signal: bold, repeated on slides 9 and 22 :: source: R01
L05.question.P1: A gas expands from 0.1 m3 to 0.3 m3 at constant pressure of 200 kPa. Calculate the boundary work. | source: R02 Q3 | type: calculation | marks: 4 | verb: calculate | level: 3 | objectives: O2 | needs: F1, M1 | answerable: FULL | answer: W = P(V2 - V1) = 200 x 0.2 = 40 kJ, out of the system | answer.basis: WORKED-BY-PLANNER
L05.question.X1: Explain why work done depends on the path between two states. | url: <full URL of the page> | type: short answer | marks: not stated | level: 2 | objectives: O1 | needs: C1, E1 | answer: area under the P-V curve differs for each path, so W is not a property
L05.question.D1: A gas is compressed polytropically with n = 1.3 from 100 kPa, 0.5 m3 to 0.1 m3. Determine the work and state its direction. | modelled.on: P1 | type: calculation | marks: 6 | level: 3 | objectives: O2 | needs: M1, T1 | answer: P2 = 810 kPa, W = -103 kJ, work is done on the gas
L05.difficult.DT1: Choosing the system boundary :: students mix closed and open system forms of the first law :: fix: draw the boundary and ask whether mass crosses it :: evidence: <full URL of the page> | basis: RESEARCHED
L05.tricky.T1: Sign convention for work :: some textbooks use work in as positive, so signs flip between sources :: avoid: write the convention at the top of every solution :: evidence: <full URL of the page> | basis: RESEARCHED
L05.forgettable.FG1: Convert kPa x m3 to kJ and check units before the final answer :: hook: kPa times m3 is already kJ :: evidence: none | basis: INFERRED
L05.score.nss: 6/10 | objectives 2 | explanation 1 | examples 1 | definitions 2 | self-contained 0
L05.score.note.depth: 2
L05.score.question.depth.max: 4
L05.score.question.depth.typical: 3
L05.score.depth.gap: 2
L05.score.coverage: 62 | working: (4x1 + 8x1 + 8x0.5 + 6x0)/26
L05.score.objective.coverage: 75 | working: 3 of 4 objectives hit
L05.target.depth: 4
L05.verdict.note: THIN
L05.verdict.balance: UNBALANCED
L05.verdict.bank: SPARSE
L05.research.tier: 3
L05.research.rounds: 1
L05.score.coverage.after: 90
L05.score.depth.gap.after: 0
L05.verdict.final: BALANCED-AFTER-SUPPLEMENT
L05.gap.G1: No worked example of a polytropic process :: status: CLOSED by REF2
L05.supplement.S1: Polytropic work derivation :: integrating P dV with PV^n constant gives W = (P2V2 - P1V1)/(1 - n) :: source: REF2 :: closes: G1
L05.reference.REF1: Why is work a path function | url: <full URL of the page> | site: physics.stackexchange.com | list: APPROVED | used.for: difficulty | opened: YES
L05.reference.REF2: Thermodynamics, lecture 4 notes | url: <full URL of the page> | site: ocw.mit.edu | list: APPROVED | used.for: supplement, question | opened: YES
L05.study.priority: <HIGH, MED or LOW> :: <the reason, taken from this lesson's own verdicts and findings>
L05.study.time.weight: 1.5
===== END BLOCK: L05 =====
```

Field notes for a LESSON block:

| Key group | What goes in it |
|---|---|
| `status` | `COMPLETE`, or `RESEARCH-PENDING` when web research could not be run. |
| `sources` | Resource IDs with page, slide or question numbers. |
| `objectives.origin` | `STATED`, `RESEARCHED` or `DERIVED`. |
| `objective.On` | The objective, its depth level (1 to 6), and where it comes from. |
| `concept.Cn` | Every heading and sub-topic in the note: name, a 1 to 3 sentence explanation, source, objectives it serves. |
| `definition.DFn`, `formula.Fn`, `method.Mn`, `example.EXn` | Every definition, formula (with symbols, units and conditions of use), procedure (numbered steps) and worked example in the note. |
| `emphasis.En` | Details the lecturer stressed, with the signal that showed it: bold, underline, capitals, colour, a "note" or "important" box, repetition, an exam hint. |
| `question.Pn` | Provided questions (from the user's assignments, practice sets, past papers). Record the full text. |
| `question.Xn` | External questions found online. Paraphrase the question and give the URL. |
| `question.Dn` | Questions derived by study-planner, modelled on the provided ones. |
| `difficult.DTn` | Ideas students find hard to understand. |
| `tricky.Tn` | Traps, common mistakes and counter-intuitive points. |
| `forgettable.FGn` | Details, steps, conditions, units and exceptions that are easy to forget. |
| `score.*`, `verdict.*`, `research.*`, `target.depth` | From balance-scoring.md, with the working shown. |
| `gap.Gn` | Each thing the note is missing for the questions or objectives. `status`: CLOSED by a reference, or OPEN. |
| `supplement.Sn` | Content brought in from outside the note to close a gap. Always names its reference. |
| `reference.REFn` | Every outside page actually opened for this lesson. `list`: APPROVED or VETTED. `used.for`: objective, difficulty, supplement, question. |
| `study.priority` | HIGH, MED or LOW with the reason. HIGH when the lesson was UNBALANCED, has an OPEN gap, or has 3 or more researched difficulty findings. |
| `study.time.weight` | Relative study time: 1.0 is an average lesson, range 0.5 to 2.0. |

Every question line carries these fields: `type`, `marks`, `level`, `objectives`, `needs`, `answer`. Provided questions add `source`, `verb`, `answerable` and `answer.basis` (`PROVIDED-SOLUTION` or `WORKED-BY-PLANNER`). External questions add `url`. Derived questions add `modelled.on`.

Every difficulty line (`difficult`, `tricky`, `forgettable`) ends with `evidence:` and `basis:`. `basis: RESEARCHED` needs a URL that was actually opened. `basis: INFERRED` means it was worked out from the note and questions, with `evidence: none`.

## 4. Minimum content for a lesson block

A lesson block may be written only when all of these hold:

1. Every heading of the lesson note appears in at least one `concept` line.
2. Every objective has a level and an origin.
3. Every provided question that belongs to the lesson has its own `question.P` line with every field filled.
4. Every objective has at least 2 questions at the lesson's tested depth (3 in TEST-READY mode), counting P, X and D questions together, each with an answer.
5. Every `tricky` item is exercised by at least one question (the question lists it under `needs`).
6. There are at least 3 difficulty findings in total across `difficult`, `tricky` and `forgettable`.
7. All score, verdict and research keys are filled, with working shown for coverage.

## 5. Saving the memory

The user does not want to see the memory. Keep it out of the visible reply whenever it can be stored somewhere else. After writing blocks, do these in order:

0. **Study Time tools (preferred when connected).** Save with the tools instead of rewriting the file. They write whole blocks to disk (rule 3 still holds for the file), back up the old copy, and re-index the memory, so the other skills read it at once.
   - **A new or rebuilt block:** call `memory_write_block` with `memory_path` (the course folder or its `study-time-memory.md`, created if missing) and `blocks`: the whole new block or blocks, each with header and END line. Send only the blocks written in this run, never the unchanged ones. If the REV you wrote is not above the current one, the tool raises it. The tool also rewrites `lesson.index.<lesson>`, `memory.status` and `memory.last.update` in the COURSE block to match, so do not resend the COURSE block for those. Pass `reason`, for example `continued: L04`.
   - **A few changed keys:** call `memory_patch` with `block` and `set` (key to value; lesson keys may leave out the `L05.` prefix) or `remove`. The tool writes that block as REV plus 1. Use it for the COURSE lines changed at P15 and for small fixes.
   - **If the reply is an error** with code `BLOCK_INVALID` or `BLOCK_INCOMPLETE`, fix each rule it lists and send again, at most two tries. If it still fails, use step 1 or 2 below and list the rule numbers in the report. Never pass `allow_errors` unless the user asked to save an unfinished block.
   - Then tell the user in one line: "Memory saved to study-time-memory.md." Do not print the blocks, and skip steps 1 to 3.

1. **Memory file (without the tools).** If you can create and edit files (for example in Claude Code, or in Cowork with a folder open), save all current blocks to `study-time-memory.md` next to the course materials, replacing the previous copy. Then do not print the blocks. Tell the user in one line: "Memory saved to study-time-memory.md."
2. **If you cannot save it as a file.** The memory then has nowhere else to live, and the other Study Time skills can only read what is in the chat. Finish the whole report first. Then, as the very last thing in the reply, add the line "Study Time memory (stored here so the other skills can read it, you can ignore it):" followed by the blocks in one code block. Add nothing after it. Do not comment on it or explain its contents.
3. Never print the blocks in the middle of a reply, never print them twice, and never print them when step 1 succeeded.
4. Never save Study Time findings to Claude's memory feature or other saved memories.

## 6. Showing the memory on request

Show the memory only when the user asks: "show memory", "export memory" or "consolidate memory". Then print the current copy (highest REV) of every block, COURSE first and then lessons in order, word for word, inside code blocks. Do not reword, shorten or skip anything. If it will not fit in one response, stop at a block boundary, say which blocks remain, and continue when the user replies "continue".
