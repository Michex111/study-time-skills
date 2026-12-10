# Balance scoring: does the lesson note match the questions?

Use this file at P7, P8, P10 and P11 of the study-planner flowchart. Score every lesson separately. Decisions come from the numbers and thresholds below, never from a general impression. Write the working into the memory keys so the user can check it.

## 1. Depth scale (levels 1 to 6)

Use this scale for objectives, for what a note teaches, and for what a question demands.

| Level | Name | The student has to... | Typical command verbs |
|---|---|---|---|
| 1 | Remember | recall a fact, definition or formula | define, list, state, name, identify, label |
| 2 | Understand | explain an idea in their own words or interpret it | explain, describe, summarise, classify, give an example |
| 3 | Apply | use a known method in a familiar situation, including routine calculations | calculate, solve, use, implement, show, determine |
| 4 | Analyse | break a problem down, combine several ideas, work in an unfamiliar setting, find an error | analyse, derive, compare and contrast, debug, deduce |
| 5 | Evaluate | judge, justify or choose between options with reasons | evaluate, justify, assess, critique, recommend |
| 6 | Create | design or build something new, or produce an open-ended synthesis or non-routine proof | design, formulate, develop, propose, construct |

When a question sits between two levels, use the higher one. A multi-part question takes the level of its hardest part.

## 2. Note Sufficiency Score (NSS), 0 to 10

Score five criteria, 0, 1 or 2 each, and add them.

| Criterion | 2 | 1 | 0 |
|---|---|---|---|
| Objectives | listed explicitly in the note or syllabus | hinted at (an agenda or outline only) | absent |
| Explanation | every concept is explained with reasoning | some concepts are only named or listed | mostly bare bullet fragments |
| Examples | a worked example or case for every method or major concept | examples for some | none |
| Definitions | every term and symbol is defined | some are undefined | many are undefined |
| Self-contained | can be understood without outside material | needs some outside reading | relies on the spoken lecture or a textbook throughout |

If the lesson has no lecture note at all, NSS = 0 and note depth = 0.

## 3. Depth numbers

- **Note depth (ND):** the highest level the note actually teaches through explanation or demonstration. A topic that is only named does not count. Definitions only is 1, explanations is 2, worked applications is 3, worked multi-step or compare-and-contrast analysis is 4, worked critique or justification is 5, worked design is 6.
- **Question depth, max (QD.max):** the highest level of any provided question for the lesson.
- **Question depth, typical (QD.typ):** the most common level among the provided questions. On a tie, take the higher level.
- **Depth gap (DG):** QD.max minus ND, or 0 if that is negative.
- **Target depth:** QD.max. If there are no provided questions, the highest objective level.

## 4. Coverage numbers

Rate each provided question for whether the note alone contains what is needed to answer it:

- FULL = 1.0: every concept, formula and method needed is in the note.
- PARTIAL = 0.5: some of what is needed is in the note.
- NONE = 0: the note does not cover it.

**Coverage (COV)** = 100 x (sum of marks x rating) / (sum of marks). If marks are not given, treat every question as 1 mark. Round to a whole number.

**Objective coverage (OCQ)** = 100 x (objectives tested by at least one provided question) / (number of objectives). Round to a whole number.

## 5. Verdicts

| Verdict | Value | Rule |
|---|---|---|
| `verdict.note` | SUFFICIENT | NSS 8 to 10 |
| | THIN | NSS 5 to 7 |
| | INSUFFICIENT | NSS 0 to 4 |
| `verdict.balance` | BALANCED | COV 85 or more, and DG = 0 |
| | STRETCHED | COV 60 to 84, or DG = 1 |
| | UNBALANCED | COV below 60, or DG 2 or more |
| `verdict.bank` | ADEQUATE | 5 or more provided questions, and OCQ 80 or more |
| | SPARSE | 1 to 4 provided questions, or OCQ below 80 |
| | NONE | no provided questions |

For `verdict.balance`, check UNBALANCED first, then STRETCHED, then BALANCED. The first rule that matches wins.

## 6. Research tier (decision P10)

Every lesson gets Tier 1. The verdicts decide whether it also gets Tier 2 or Tier 3.

| Tier | Triggered when | What must be done |
|---|---|---|
| 3: full supplement | `verdict.note` is INSUFFICIENT, or `verdict.balance` is UNBALANCED, or `verdict.bank` is NONE | For every objective: at least 1 explanatory resource, plus a worked-example source where the objective is procedural. For the lesson: at least 1 article or extended reading, at least 5 similar-course questions spanning the depth range up to the target depth, and at least 2 discussion threads. |
| 2: targeted supplement | Tier 3 not triggered, and `verdict.note` is THIN, or `verdict.balance` is STRETCHED, or `verdict.bank` is SPARSE | For each gap only: at least 1 explanatory resource per concept rated PARTIAL or NONE, and at least 2 similar questions per objective that no provided question tests. |
| 1: baseline only | all three verdicts are SUFFICIENT, BALANCED and ADEQUATE | Mandatory research only: difficulty findings and objective check (research-protocol.md R2). |

Check Tier 3 first, then Tier 2, then Tier 1.

## 7. Re-scoring after a supplement (P11 and P11a)

After each supplement round, rate every provided question again, this time against the note plus the `supplement` and `reference` entries:

- `score.coverage.after` uses the same formula as COV.
- `score.depth.gap.after` = QD.max minus the higher of ND and the highest level the supplements demonstrate, or 0 if negative.

The gaps are closed when `score.coverage.after` is 85 or more, `score.depth.gap.after` is 0, and every objective has at least one explanatory entry (a concept or a supplement).

- Closed: `verdict.final` = BALANCED-AFTER-SUPPLEMENT.
- Not closed after round 1: run round 2, aimed only at what is still open, using different sources and search wording.
- Not closed after round 2: stop. Record each remaining gap as OPEN, set `verdict.final` = OPEN-GAP, and report it to the user.

A Tier 1 lesson has `verdict.final` = BALANCED, `research.rounds` = 0, and the two "after" scores equal to the originals.

## 8. Special cases

| Situation | What to do |
|---|---|
| No provided questions for the lesson | COV and OCQ are `not applicable`. `verdict.bank` = NONE. For `verdict.balance`, compare the highest objective level with ND: gap 0 is BALANCED, 1 is STRETCHED, 2 or more is UNBALANCED. Tier 3 applies because the bank is NONE. |
| No lecture note for the lesson | NSS = 0, ND = 0, `verdict.note` = INSUFFICIENT, Tier 3. Build the lesson from approved sources and label every concept line with its reference instead of a resource ID. |
| A question spans two lessons | Record it in the lesson that supplies its hardest part and list the other lesson under `needs`. Count it once. |
| A question cannot be matched to any lesson | Record it in the COURSE block report as unmatched and ask the user which lesson it belongs to. Do not force it into a lesson. |
| Solutions are provided | Use them for `answer` and set `answer.basis: PROVIDED-SOLUTION`. Rate answerability against the note, not against the solutions. |

## 9. Worked example

A lesson has 4 stated objectives and 5 provided questions.

| Question | Marks | Level | Rating | Marks x rating |
|---|---|---|---|---|
| P1 | 2 | 1 | FULL | 2 |
| P2 | 4 | 3 | FULL | 4 |
| P3 | 6 | 3 | PARTIAL | 3 |
| P4 | 8 | 4 | PARTIAL | 4 |
| P5 | 10 | 4 | NONE | 0 |
| Total | 30 | | | 13 |

- COV = 100 x 13 / 30 = 43.
- NSS: objectives 2, explanation 1, examples 0, definitions 2, self-contained 1. Total 6, so `verdict.note` = THIN.
- ND = 2 (the note explains but shows no applications). QD.max = 4. QD.typ = 4 (levels 3 and 4 tie, take the higher). DG = 2.
- `verdict.balance`: COV is below 60, so UNBALANCED.
- The questions test 3 of the 4 objectives, so OCQ = 75. There are 5 questions but OCQ is below 80, so `verdict.bank` = SPARSE.
- Tier: `verdict.balance` is UNBALANCED, so Tier 3.
- After round 1, supplements cover the method for P3 and P4 fully and P5 partly: (2 + 4 + 6 + 8 + 5) / 30 = 83. Not closed, so run round 2 aimed at P5.
- After round 2, P5 is fully covered: 30 / 30 = 100, depth gap after = 0. `verdict.final` = BALANCED-AFTER-SUPPLEMENT, `research.rounds` = 2.
