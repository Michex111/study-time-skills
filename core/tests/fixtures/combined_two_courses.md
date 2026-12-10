===== STUDY-TIME-MEMORY | BLOCK: COURSE | REV: 3 =====
memory.schema: study-time/1
memory.status: IN-PROGRESS
memory.last.update: 2026-11-20
memory.last.update.reason: continued: L02
memory.last.mode: STANDARD
course.title: Introductory Probability
course.code: STAT 1010
course.level: Year 1 undergraduate
course.institution: not stated
course.objectives.origin: DERIVED
course.objective.CO1: Count outcomes and compute probabilities for equally likely events | level: 3
course.objective.CO2: Apply conditional probability and Bayes' rule | level: 3
course.assessment.format: 3 problem sets (5 questions each) + final exam (8 short structured questions)
course.assessment.depth.profile: L1 10% | L2 20% | L3 60% | L4 10% | L5 0% | L6 0%
course.assessment.command.verbs: compute, find, explain, show
course.assessment.timing: not stated
resource.R01: file: Week1_Counting.pdf | type: LECTURE-NOTE | covers: L01 | length: 18 slides | read: FULL | note: none
resource.R02: file: Week2_Conditional.pdf | type: LECTURE-NOTE | covers: L02 | length: 22 slides | read: FULL | note: none
resource.R03: file: ProblemSet1.pdf | type: ASSIGNMENT | covers: L01, L02 | length: 5 questions | read: FULL | note: no solutions provided
resource.R04: file: Week3_RandomVariables.pdf | type: LECTURE-NOTE | covers: L03 | length: 20 slides | read: INDEXED | note: none
lesson.index.L01: title: Counting and sample spaces | status: COMPLETE | rev: 1 | note: SUFFICIENT | final: BALANCED | tier: 1 | bank: 5 | priority: MED
lesson.index.L02: title: Conditional probability | status: COMPLETE | rev: 2 | note: THIN | final: BALANCED-AFTER-SUPPLEMENT | tier: 2 | bank: 5 | priority: HIGH
lesson.index.L03: title: Random variables | status: PENDING | rev: 0 | note: not scored | final: not scored | tier: not set | bank: 0 | priority: not set
course.difficulty.top.1: L02.T1 :: confusing P(A|B) with P(B|A)
course.difficulty.top.2: L01.T1 :: ordered versus unordered selections
course.gap.open.1: none
course.reference.G1: Probability course outline | url: https://example.edu/stat1010/outline | site: example.edu | list: VETTED | used.for: course objectives | opened: YES
===== END BLOCK: COURSE =====

===== STUDY-TIME-MEMORY | BLOCK: L01 | REV: 1 =====
L01.title: Counting and sample spaces
L01.status: COMPLETE
L01.sources: R01 slides 1-18 :: R03 Q1-Q2
L01.prerequisites: none
L01.objectives.origin: STATED
L01.objective.O1: List the sample space of a simple experiment | level: 2 | evidence: R01 slide 2
L01.objective.O2: Count arrangements with permutations and combinations | level: 3 | evidence: R01 slide 2
L01.concept.C1: Sample space :: the set of all possible outcomes of an experiment :: source: R01 slide 4 | objectives: O1
L01.concept.C2: Permutations and combinations :: ordered and unordered selections without replacement :: source: R01 slide 9 | objectives: O2
L01.definition.DF1: Event :: any subset of the sample space :: source: R01 slide 5
L01.formula.F1: Combinations :: C(n, k) = n! / (k! (n - k)!) :: n items, choose k :: use when: order does not matter, no replacement :: source: R01 slide 11
L01.formula.F2: Permutations :: P(n, k) = n! / (n - k)! :: n items, arrange k :: use when: order matters, no replacement :: source: R01 slide 10
L01.method.M1: Equally likely probability :: 1) count the sample space 2) count favourable outcomes 3) divide :: use when: all outcomes equally likely :: source: R01 slide 14
L01.example.EX1: Committee of 3 from 10 :: shows C(10, 3) = 120 :: source: R01 slide 12
L01.emphasis.E1: Decide whether order matters before counting :: signal: boxed, repeated on slides 9 and 16 :: source: R01
L01.question.P1: How many ways can a committee of 4 be chosen from 9 people? | source: R03 Q1 | type: calculation | marks: 3 | verb: compute | level: 3 | objectives: O2 | needs: F1, T1 | answerable: FULL | answer: C(9, 4) = 126 | answer.basis: WORKED-BY-PLANNER
L01.question.P2: List the sample space when two coins are tossed. | source: R03 Q2 | type: short answer | marks: 2 | verb: find | level: 2 | objectives: O1 | needs: C1 | answerable: FULL | answer: {HH, HT, TH, TT} | answer.basis: WORKED-BY-PLANNER
L01.question.X1: In how many ways can 5 runners finish first, second and third? | url: https://math.stackexchange.com/questions/1000001 | type: calculation | marks: not stated | level: 3 | objectives: O2 | needs: F2, T1 | answer: P(5, 3) = 60
L01.question.D1: A die is rolled twice. Write the sample space and count it. | modelled.on: P2 | type: short answer | marks: 2 | level: 2 | objectives: O1 | needs: C1, M1 | answer: 36 ordered pairs (i, j) with i, j from 1 to 6
L01.question.D2: Find the probability that a 5-card hand from a 52-card deck has exactly 2 aces. | modelled.on: P1 | type: calculation | marks: 4 | level: 3 | objectives: O2 | needs: F1, M1, FG1 | answer: C(4,2) C(48,3) / C(52,5) = 103776 / 2598960 = 0.0399
L01.difficult.DT1: Choosing between permutations and combinations :: students apply the wrong formula :: fix: ask whether swapping two chosen items gives a new outcome :: evidence: https://math.stackexchange.com/questions/1000002 | basis: RESEARCHED
L01.tricky.T1: Ordered versus unordered selections :: counting ordered pairs when order does not matter doubles the count :: avoid: state "order matters" or "order does not matter" first :: evidence: https://example.edu/stat1010/common-mistakes | basis: RESEARCHED
L01.forgettable.FG1: 0! equals 1 :: hook: there is exactly one way to arrange nothing :: evidence: none | basis: INFERRED
L01.score.nss: 8/10 | objectives 2 | explanation 2 | examples 2 | definitions 1 | self-contained 1
L01.score.note.depth: 3
L01.score.question.depth.max: 3
L01.score.question.depth.typical: 3
L01.score.depth.gap: 0
L01.score.coverage: 92 | working: (5x1 + 6x1 + 1x0.5)/12.5
L01.score.objective.coverage: 100 | working: 2 of 2 objectives hit
L01.target.depth: 3
L01.verdict.note: SUFFICIENT
L01.verdict.balance: BALANCED
L01.verdict.bank: ADEQUATE
L01.research.tier: 1
L01.research.rounds: 0
L01.score.coverage.after: 92
L01.score.depth.gap.after: 0
L01.verdict.final: BALANCED
L01.reference.REF1: Permutation or combination | url: https://math.stackexchange.com/questions/1000002 | site: math.stackexchange.com | list: APPROVED | used.for: difficulty | opened: YES
L01.study.priority: MED :: balanced lesson with one researched trap
L01.study.time.weight: 1.0
===== END BLOCK: L01 =====

===== STUDY-TIME-MEMORY | BLOCK: L02 | REV: 2 =====
L02.title: Conditional probability
L02.status: COMPLETE
L02.sources: R02 slides 1-22 :: R03 Q3-Q5
L02.prerequisites: L01
L02.objectives.origin: STATED
L02.objective.O1: Compute conditional probabilities from a table | level: 3 | evidence: R02 slide 2
L02.objective.O2: Apply Bayes' rule to update a probability | level: 3 | evidence: R02 slide 2
L02.concept.C1: Conditional probability :: the probability of A given that B has happened, P(A|B) = P(A and B) / P(B) :: source: R02 slide 5 | objectives: O1
L02.concept.C2: Bayes' rule :: reverses a conditional using the prior and the likelihood :: source: R02 slide 14 | objectives: O2
L02.formula.F1: Conditional probability :: P(A|B) = P(A ∩ B) / P(B) :: use when: P(B) > 0 :: source: R02 slide 6
L02.formula.F2: Bayes' rule :: P(A|B) = P(B|A) P(A) / P(B) :: use when: the reverse conditional is known :: source: R02 slide 15
L02.method.M1: Total probability :: 1) split on a partition 2) weight each conditional 3) add :: use when: P(B) is not given directly :: source: R02 slide 17
L02.example.EX1: Disease test :: shows a 99% accurate test giving P(disease|positive) = 0.09 :: source: R02 slide 19
L02.emphasis.E1: P(A|B) is not P(B|A) :: signal: red box, exam hint :: source: R02
L02.question.P1: From the two-way table, find P(smoker | lung disease). | source: R03 Q3 | type: calculation | marks: 3 | verb: find | level: 3 | objectives: O1 | needs: F1, T1 | answerable: FULL | answer: 40 / 50 = 0.8 | answer.basis: WORKED-BY-PLANNER
L02.question.P2: A test is 95% sensitive and 90% specific; prevalence is 2%. Find P(disease | positive). | source: R03 Q4 | type: calculation | marks: 5 | verb: compute | level: 3 | objectives: O2 | needs: F2, M1, T1 | answerable: FULL | answer: 0.019 / (0.019 + 0.098) = 0.162 | answer.basis: WORKED-BY-PLANNER
L02.question.X1: Explain why P(A|B) and P(B|A) usually differ. | url: https://stats.stackexchange.com/questions/2000001 | type: short answer | marks: not stated | level: 2 | objectives: O1 | needs: E1, T1 | answer: they divide the same joint probability by different marginals
L02.question.D1: Given P(A) = 0.3, P(B) = 0.5 and P(A ∩ B) = 0.15, find P(A|B). | modelled.on: P1 | type: calculation | marks: 2 | level: 3 | objectives: O1 | needs: F1 | answer: 0.15 / 0.5 = 0.3
L02.question.D2: 1% of parts are faulty; a check flags 98% of faulty and 3% of good parts. Find P(faulty | flagged). | modelled.on: P2 | type: calculation | marks: 5 | level: 3 | objectives: O2 | needs: F2, M1, FG1 | answer: 0.0098 / (0.0098 + 0.0297) = 0.248
L02.difficult.DT1: Base-rate neglect :: students ignore the prior when it is small :: fix: work with counts out of 1000 :: evidence: https://example.edu/stat1010/bayes-misconceptions | basis: RESEARCHED
L02.tricky.T1: Confusing P(A|B) with P(B|A) :: the reverse conditional is used in place of the asked one :: avoid: write the event after the bar in words first :: evidence: https://stats.stackexchange.com/questions/2000001 | basis: RESEARCHED
L02.forgettable.FG1: Total probability in the denominator of Bayes' rule :: hook: the bottom line adds every way B can happen :: evidence: none | basis: INFERRED
L02.score.nss: 6/10 | objectives 2 | explanation 1 | examples 1 | definitions 1 | self-contained 1
L02.score.note.depth: 2
L02.score.question.depth.max: 3
L02.score.question.depth.typical: 3
L02.score.depth.gap: 1
L02.score.coverage: 70 | working: (4x1 + 6x0.5 + 2x0.5)/11
L02.score.objective.coverage: 100 | working: 2 of 2 objectives hit
L02.target.depth: 3
L02.verdict.note: THIN
L02.verdict.balance: UNBALANCED
L02.verdict.bank: ADEQUATE
L02.research.tier: 2
L02.research.rounds: 1
L02.score.coverage.after: 90
L02.score.depth.gap.after: 0
L02.verdict.final: BALANCED-AFTER-SUPPLEMENT
L02.gap.G1: No worked example of total probability :: status: CLOSED by REF1
L02.gap.G2: No practice on tree diagrams :: status: OPEN
L02.supplement.S1: Total probability worked example :: weights each branch of a partition :: source: REF1 :: closes: G1
L02.reference.REF1: Law of total probability | url: https://openstax.org/books/introductory-statistics/pages/3-4 | site: openstax.org | list: APPROVED | used.for: supplement | opened: YES
L02.study.priority: HIGH :: unbalanced note and one open gap
L02.study.time.weight: 1.5
===== END BLOCK: L02 =====

===== STUDY-TIME-MEMORY | BLOCK: COURSE | REV: 3 =====
memory.schema: study-time/1
memory.status: IN-PROGRESS
memory.last.update: 2026-11-20
memory.last.update.reason: continued: L02
memory.last.mode: STANDARD
course.title: Linear Algebra I
course.code: MATH 1200
course.level: Year 1 undergraduate
course.institution: not stated
course.objectives.origin: DERIVED
course.objective.CO1: Count outcomes and compute probabilities for equally likely events | level: 3
course.objective.CO2: Apply conditional probability and Bayes' rule | level: 3
course.assessment.format: 3 problem sets (5 questions each) + final exam (8 short structured questions)
course.assessment.depth.profile: L1 10% | L2 20% | L3 60% | L4 10% | L5 0% | L6 0%
course.assessment.command.verbs: compute, find, explain, show
course.assessment.timing: not stated
resource.R01: file: Week1_Counting.pdf | type: LECTURE-NOTE | covers: L01 | length: 18 slides | read: FULL | note: none
resource.R02: file: Week2_Conditional.pdf | type: LECTURE-NOTE | covers: L02 | length: 22 slides | read: FULL | note: none
resource.R03: file: ProblemSet1.pdf | type: ASSIGNMENT | covers: L01, L02 | length: 5 questions | read: FULL | note: no solutions provided
resource.R04: file: Week3_RandomVariables.pdf | type: LECTURE-NOTE | covers: L03 | length: 20 slides | read: INDEXED | note: none
lesson.index.L01: title: Counting and sample spaces | status: COMPLETE | rev: 1 | note: SUFFICIENT | final: BALANCED | tier: 1 | bank: 5 | priority: MED
lesson.index.L02: title: Conditional probability | status: COMPLETE | rev: 2 | note: THIN | final: BALANCED-AFTER-SUPPLEMENT | tier: 2 | bank: 5 | priority: HIGH
lesson.index.L03: title: Random variables | status: PENDING | rev: 0 | note: not scored | final: not scored | tier: not set | bank: 0 | priority: not set
course.difficulty.top.1: L02.T1 :: confusing P(A|B) with P(B|A)
course.difficulty.top.2: L01.T1 :: ordered versus unordered selections
course.gap.open.1: none
course.reference.G1: Probability course outline | url: https://example.edu/stat1010/outline | site: example.edu | list: VETTED | used.for: course objectives | opened: YES
===== END BLOCK: COURSE =====

===== STUDY-TIME-MEMORY | BLOCK: L01 | REV: 1 =====
L01.title: Counting and sample spaces
L01.status: COMPLETE
L01.sources: R01 slides 1-18 :: R03 Q1-Q2
L01.prerequisites: none
L01.objectives.origin: STATED
L01.objective.O1: List the sample space of a simple experiment | level: 2 | evidence: R01 slide 2
L01.objective.O2: Count arrangements with permutations and combinations | level: 3 | evidence: R01 slide 2
L01.concept.C1: Sample space :: the set of all possible outcomes of an experiment :: source: R01 slide 4 | objectives: O1
L01.concept.C2: Permutations and combinations :: ordered and unordered selections without replacement :: source: R01 slide 9 | objectives: O2
L01.definition.DF1: Event :: any subset of the sample space :: source: R01 slide 5
L01.formula.F1: Combinations :: C(n, k) = n! / (k! (n - k)!) :: n items, choose k :: use when: order does not matter, no replacement :: source: R01 slide 11
L01.formula.F2: Permutations :: P(n, k) = n! / (n - k)! :: n items, arrange k :: use when: order matters, no replacement :: source: R01 slide 10
L01.method.M1: Equally likely probability :: 1) count the sample space 2) count favourable outcomes 3) divide :: use when: all outcomes equally likely :: source: R01 slide 14
L01.example.EX1: Committee of 3 from 10 :: shows C(10, 3) = 120 :: source: R01 slide 12
L01.emphasis.E1: Decide whether order matters before counting :: signal: boxed, repeated on slides 9 and 16 :: source: R01
L01.question.P1: How many ways can a committee of 4 be chosen from 9 people? | source: R03 Q1 | type: calculation | marks: 3 | verb: compute | level: 3 | objectives: O2 | needs: F1, T1 | answerable: FULL | answer: C(9, 4) = 126 | answer.basis: WORKED-BY-PLANNER
L01.question.P2: List the sample space when two coins are tossed. | source: R03 Q2 | type: short answer | marks: 2 | verb: find | level: 2 | objectives: O1 | needs: C1 | answerable: FULL | answer: {HH, HT, TH, TT} | answer.basis: WORKED-BY-PLANNER
L01.question.X1: In how many ways can 5 runners finish first, second and third? | url: https://math.stackexchange.com/questions/1000001 | type: calculation | marks: not stated | level: 3 | objectives: O2 | needs: F2, T1 | answer: P(5, 3) = 60
L01.question.D1: A die is rolled twice. Write the sample space and count it. | modelled.on: P2 | type: short answer | marks: 2 | level: 2 | objectives: O1 | needs: C1, M1 | answer: 36 ordered pairs (i, j) with i, j from 1 to 6
L01.question.D2: Find the probability that a 5-card hand from a 52-card deck has exactly 2 aces. | modelled.on: P1 | type: calculation | marks: 4 | level: 3 | objectives: O2 | needs: F1, M1, FG1 | answer: C(4,2) C(48,3) / C(52,5) = 103776 / 2598960 = 0.0399
L01.difficult.DT1: Choosing between permutations and combinations :: students apply the wrong formula :: fix: ask whether swapping two chosen items gives a new outcome :: evidence: https://math.stackexchange.com/questions/1000002 | basis: RESEARCHED
L01.tricky.T1: Ordered versus unordered selections :: counting ordered pairs when order does not matter doubles the count :: avoid: state "order matters" or "order does not matter" first :: evidence: https://example.edu/stat1010/common-mistakes | basis: RESEARCHED
L01.forgettable.FG1: 0! equals 1 :: hook: there is exactly one way to arrange nothing :: evidence: none | basis: INFERRED
L01.score.nss: 8/10 | objectives 2 | explanation 2 | examples 2 | definitions 1 | self-contained 1
L01.score.note.depth: 3
L01.score.question.depth.max: 3
L01.score.question.depth.typical: 3
L01.score.depth.gap: 0
L01.score.coverage: 92 | working: (5x1 + 6x1 + 1x0.5)/12.5
L01.score.objective.coverage: 100 | working: 2 of 2 objectives hit
L01.target.depth: 3
L01.verdict.note: SUFFICIENT
L01.verdict.balance: BALANCED
L01.verdict.bank: ADEQUATE
L01.research.tier: 1
L01.research.rounds: 0
L01.score.coverage.after: 92
L01.score.depth.gap.after: 0
L01.verdict.final: BALANCED
L01.reference.REF1: Permutation or combination | url: https://math.stackexchange.com/questions/1000002 | site: math.stackexchange.com | list: APPROVED | used.for: difficulty | opened: YES
L01.study.priority: MED :: balanced lesson with one researched trap
L01.study.time.weight: 1.0
===== END BLOCK: L01 =====

===== STUDY-TIME-MEMORY | BLOCK: L02 | REV: 2 =====
L02.title: Conditional probability
L02.status: COMPLETE
L02.sources: R02 slides 1-22 :: R03 Q3-Q5
L02.prerequisites: L01
L02.objectives.origin: STATED
L02.objective.O1: Compute conditional probabilities from a table | level: 3 | evidence: R02 slide 2
L02.objective.O2: Apply Bayes' rule to update a probability | level: 3 | evidence: R02 slide 2
L02.concept.C1: Conditional probability :: the probability of A given that B has happened, P(A|B) = P(A and B) / P(B) :: source: R02 slide 5 | objectives: O1
L02.concept.C2: Bayes' rule :: reverses a conditional using the prior and the likelihood :: source: R02 slide 14 | objectives: O2
L02.formula.F1: Conditional probability :: P(A|B) = P(A ∩ B) / P(B) :: use when: P(B) > 0 :: source: R02 slide 6
L02.formula.F2: Bayes' rule :: P(A|B) = P(B|A) P(A) / P(B) :: use when: the reverse conditional is known :: source: R02 slide 15
L02.method.M1: Total probability :: 1) split on a partition 2) weight each conditional 3) add :: use when: P(B) is not given directly :: source: R02 slide 17
L02.example.EX1: Disease test :: shows a 99% accurate test giving P(disease|positive) = 0.09 :: source: R02 slide 19
L02.emphasis.E1: P(A|B) is not P(B|A) :: signal: red box, exam hint :: source: R02
L02.question.P1: From the two-way table, find P(smoker | lung disease). | source: R03 Q3 | type: calculation | marks: 3 | verb: find | level: 3 | objectives: O1 | needs: F1, T1 | answerable: FULL | answer: 40 / 50 = 0.8 | answer.basis: WORKED-BY-PLANNER
L02.question.P2: A test is 95% sensitive and 90% specific; prevalence is 2%. Find P(disease | positive). | source: R03 Q4 | type: calculation | marks: 5 | verb: compute | level: 3 | objectives: O2 | needs: F2, M1, T1 | answerable: FULL | answer: 0.019 / (0.019 + 0.098) = 0.162 | answer.basis: WORKED-BY-PLANNER
L02.question.X1: Explain why P(A|B) and P(B|A) usually differ. | url: https://stats.stackexchange.com/questions/2000001 | type: short answer | marks: not stated | level: 2 | objectives: O1 | needs: E1, T1 | answer: they divide the same joint probability by different marginals
L02.question.D1: Given P(A) = 0.3, P(B) = 0.5 and P(A ∩ B) = 0.15, find P(A|B). | modelled.on: P1 | type: calculation | marks: 2 | level: 3 | objectives: O1 | needs: F1 | answer: 0.15 / 0.5 = 0.3
L02.question.D2: 1% of parts are faulty; a check flags 98% of faulty and 3% of good parts. Find P(faulty | flagged). | modelled.on: P2 | type: calculation | marks: 5 | level: 3 | objectives: O2 | needs: F2, M1, FG1 | answer: 0.0098 / (0.0098 + 0.0297) = 0.248
L02.difficult.DT1: Base-rate neglect :: students ignore the prior when it is small :: fix: work with counts out of 1000 :: evidence: https://example.edu/stat1010/bayes-misconceptions | basis: RESEARCHED
L02.tricky.T1: Confusing P(A|B) with P(B|A) :: the reverse conditional is used in place of the asked one :: avoid: write the event after the bar in words first :: evidence: https://stats.stackexchange.com/questions/2000001 | basis: RESEARCHED
L02.forgettable.FG1: Total probability in the denominator of Bayes' rule :: hook: the bottom line adds every way B can happen :: evidence: none | basis: INFERRED
L02.score.nss: 6/10 | objectives 2 | explanation 1 | examples 1 | definitions 1 | self-contained 1
L02.score.note.depth: 2
L02.score.question.depth.max: 3
L02.score.question.depth.typical: 3
L02.score.depth.gap: 1
L02.score.coverage: 70 | working: (4x1 + 6x0.5 + 2x0.5)/11
L02.score.objective.coverage: 100 | working: 2 of 2 objectives hit
L02.target.depth: 3
L02.verdict.note: THIN
L02.verdict.balance: UNBALANCED
L02.verdict.bank: ADEQUATE
L02.research.tier: 2
L02.research.rounds: 1
L02.score.coverage.after: 90
L02.score.depth.gap.after: 0
L02.verdict.final: BALANCED-AFTER-SUPPLEMENT
L02.gap.G1: No worked example of total probability :: status: CLOSED by REF1
L02.gap.G2: No practice on tree diagrams :: status: OPEN
L02.supplement.S1: Total probability worked example :: weights each branch of a partition :: source: REF1 :: closes: G1
L02.reference.REF1: Law of total probability | url: https://openstax.org/books/introductory-statistics/pages/3-4 | site: openstax.org | list: APPROVED | used.for: supplement | opened: YES
L02.study.priority: HIGH :: unbalanced note and one open gap
L02.study.time.weight: 1.5
===== END BLOCK: L02 =====
