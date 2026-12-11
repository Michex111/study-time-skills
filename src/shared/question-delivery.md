# Question delivery

Shared by test-me, quiz-me and hone-skills. It decides the question format, where the questions are shown, how weak points shape the questions, and how they are marked. Open it at the delivery step every time.

## 1. Choose the format (F1)

| The user said | Format |
|---|---|
| nothing about format | **MCQ** (multiple choice). This is the default. |
| "theory", "written", "short answer", "structured", "essay", "long answer", "show working", "not multiple choice" | **THEORY** |
| "mixed", or both kinds named | **MIXED** |

Whatever the format, the content, depth and style of the questions still follow the user's own assignments and practice questions as recorded in the memory.

For THEORY and MIXED, sort each theory question:

- **SHORT:** the expected answer is a word, a value, or one to two sentences.
- **LONG:** the answer needs a paragraph or more, a derivation, a multi-step calculation with working, a diagram, or code.

## 2. Choose the channel (F2)

Where the Claude app can show artifacts, the questions can be given as an interactive quiz artifact that shows one question at a time with Hint and Next buttons. This document calls it the quiz window. Use it whenever it can be used.

Ask: **can an interactive quiz artifact be created in this chat right now?**

| Format | Quiz window available | Quiz window not available |
|---|---|---|
| MCQ | quiz window | chat |
| THEORY, SHORT questions | quiz window, as short-answer questions | chat |
| THEORY, LONG questions | chat | chat |
| MIXED | MCQ and SHORT in the quiz window, LONG in chat as "Section B" | chat, with MCQ as Section A and theory as Section B |

Rules for this decision:

1. Never say a quiz window was opened unless it was. If you cannot create it, use the chat channel and add this one line above the questions: "An interactive quiz isn't available here, so here are the questions in chat."
2. Do not try to draw a fake quiz window in chat with boxes or buttons.
3. If the user asks for one question at a time, use the chat channel in one-at-a-time mode (section 4).

## 3. Quiz window delivery

1. Write all the questions and the answer key first (the skill's own steps), then create the quiz from exactly those questions: same number, same wording, same options, same order. Do not let the quiz feature write different questions.
2. Tell the user in one line how many questions there are and what they cover.
3. When the user finishes, or returns to the chat, give the results report (section 6).

## 4. Chat delivery

Print the questions as plain numbered text. Show no answers, hints or explanations until the user has attempted them or asks.

MCQ layout:

```
**Q1.** (Lesson 5, 1 mark) Question text
A. option
B. option
C. option
D. option
```

Theory layout:

```
**Q1.** (Lesson 5, 6 marks) Question text
(a) part one [2]
(b) part two [4]
```

After the last question add: "Reply with your answers (for example 1-B, 2-D, or your written answers by number), or say **show answers**."

- **Whole-paper mode** (default in chat): print every question in one response. If they will not fit, stop at a question boundary, say how many remain, and continue when the user replies "continue".
- **One-at-a-time mode** (only when the user asks for it): print one question, wait for the answer, give feedback for that question, then print the next. Keep a running score.

## 5. Writing good questions

1. One clearly correct answer for each MCQ. Four options (A to D) unless the user's own questions use a different number.
2. Wrong options must be believable. Build them from the lesson's `tricky`, `forgettable` and `difficult` items: the answer you get with the wrong sign, the skipped step, the confused look-alike term.
3. Do not use "all of the above" or "none of the above". Do not make the correct option the longest one. Spread the correct answers evenly across A, B, C and D.
4. Each question tests one objective and names its lesson. Each question is self-contained: give every value and condition needed.
5. For theory questions copy the structure of the user's provided questions: parts, marks per part, and command verbs.
6. Check every answer by working it out before delivery. A question whose answer you cannot confirm from the memory is rewritten or dropped and replaced.
7. Do not repeat a question already used earlier in this conversation unless the user asks to retry it. Write a fresh question on the same objective.
8. Use the course's own notation, symbols, units and terminology as recorded in the memory.

## 6. Marking and the results report

Format questions, working and feedback as `formatting.md` says: maths typeset, one step per line, no memory codes.

When the user submits answers, finishes the quiz window, or says "show answers":

1. **MCQ and SHORT:** for each question show right or wrong, the correct answer, and a one or two sentence reason that says where in the lesson it comes from, in words (for example "Lesson 5, the slope formula"). If the wrong answer matches a known trap, name the trap in words.
2. **LONG theory:** mark against the marking points in the answer key. Award part marks. Show which points were earned, which were missed, and a model answer.
3. Then print the results report:

```
## Results
Score: <x> / <total> (<percent>%)

| Lesson | Objective | Questions | Correct |

### Weak areas
<each objective or item below 60%, with what to revisit, in words>

### Traps you fell into
<tricky and forgettable items that caused wrong answers>

### What to do next
<two or three Study Time skills, for example /summarise L05, /quiz-me L05, /hone-skills>
```

4. Do not write the results into the Study Time Memory. If the Study Time tools are connected, store them with `record_attempt` (`memory-contract.md` section 9.3), which keeps them in the Study Time database; then add to **What to do next** one line on how the weak points changed, in words (for example "New weak point: Bayes' rule. Improved: ordered versus unordered selections."). Without the tools the results stay in the chat.

If the user wants the answers without attempting ("show answers"), print the full answer key with reasons, and skip the score.

## 7. Aiming at weak points (blueprint step)

If the Study Time tools are connected (checked before G1, `memory-contract.md` section 9), call `get_weak_points` with the lessons in scope before planning the questions (Q2, T1 or H1).

1. If it returns weak points, aim at least 30% of the questions (rounded up) at the top ones: the objective itself, or the trap or easy-to-forget item, as each entry says. The rest of the plan's rules still hold (coverage, depth, style).
2. Tell the user in one line, in words, before the questions: "4 of 10 questions aim at your weak points: Bayes' rule and ordered versus unordered selections."
3. If it returns none, or the tools are not connected, plan as usual and say nothing about weak points.
4. In the answer key, note for each question the objective and the trouble items it tests, so marking can record them (section 6).

