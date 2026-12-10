# Research protocol

Use this file at P6a, P9 and P11 of the study-planner flowchart. It says how to research. approved-sources.md says where.

## R0. Rules for all research

1. Use Google Search and open the pages. A search result snippet is not a source: open the page and read the relevant part before recording anything from it. When the Study Time tools are connected, open the pages your search found with `web_gather`: pass up to 8 URLs and a few keywords from the objective or difficulty you are researching. It returns only the readable sections that mention them, within a token budget, refuses sites on the do-not-use list, says whether the site is on the approved list (or must pass the vetting check), caches the page so it is never fetched twice, and gives a ready `reference` value. Fill in its `used.for` before saving. Read another section of the same page with `section`, from the cache. A page that `web_gather` could not open was not opened: do not record it.
2. Search the approved list first (approved-sources.md). Go outside the list only when the approved sources do not cover the point, and only with sources that pass the vetting check in that file. Label those `list: VETTED`.
3. Record every page you used as a `reference` line with its real URL and `opened: YES`. Never record a page you did not open. Never invent a URL, a title, a quote, a past question or an institution.
4. Build search queries from the lesson: its title, its objectives, the key terms in the note, and the wording of the provided questions. Add the course level (for example "undergraduate", "first year").
5. Prefer sources at the same level as the course. A source that is far more advanced or far more basic than the lecture note is used only when nothing closer exists, and the entry says so.
6. When sources disagree with the lecture note (notation, sign convention, definition, method), keep the lecturer's version as the one to use in assessments, record the difference as a `tricky` item, and name both sources.
7. A URL may be attached to a question, a finding or a supplement only if that exact page contains it. If you wrote the question yourself, it is a derived question (`question.D`), not an external one, and it carries no URL. If a page is off-topic for the course (for example a debate forum on another subject), do not use it.
8. Paraphrase. Do not paste long passages from websites into the memory. For external questions, record a short paraphrase and the URL.
9. Do not look for posted answer keys to the user's own graded assignment. Similar questions are for learning the method.

## R1. Finding lesson objectives (P6a, only when the note does not state them)

Goal: 3 to 7 objectives for the lesson, each starting with a measurable verb and tagged with a depth level.

1. Check the user's syllabus or course outline, if one was uploaded. Objectives listed there count as STATED.
2. Search for the course itself: `"<course title>" "<course code>" syllabus learning outcomes`, `"<institution>" "<course title>" course outline`.
3. Search for the same lesson in comparable courses: `"<lesson title>" learning objectives lecture`, `site:ocw.mit.edu <lesson topic>`, and the matching chapter in an open textbook (OpenStax and LibreTexts chapters open with learning objectives).
4. Draft the objectives from at least 2 outside sources where they exist, then test each one against the lesson: keep an objective only if the note teaches it or a provided question tests it. If a provided question tests something the note does not teach, keep the objective and record a gap.
5. Add any objective that the note clearly teaches but no outside source lists.
6. Set `objectives.origin: RESEARCHED` when outside sources supplied them, or `DERIVED` when none could be found and the objectives were worked out from the note and questions alone. Record the sources as references with `used.for: objective`.

Even when objectives are STATED, run step 3 once during P9 and note in the report any standard objective for this topic that the lecturer's list leaves out. Do not add it to the lesson objectives.

## R2. Mandatory difficulty research (P9, every lesson, every time)

Goal: find what students of this lesson find difficult, tricky, or easy to forget, with evidence.

Search in three places for each lesson:

| Where | Why | Example queries |
|---|---|---|
| Student discussions (forums, Q&A sites) | the student's own voice | `<topic> confusing site:reddit.com`, `<topic> "don't understand" site:stackexchange.com`, `<topic> struggling thestudentroom`, `<topic> why does site:physicsforums.com` |
| Educators and examiners | what markers see students get wrong | `<topic> common mistakes`, `<topic> misconceptions students`, `<topic> examiner report`, `<topic> "students often"`, `<topic> common errors exam` |
| Education research | studied misconceptions | `<topic> misconceptions study`, `<topic> student difficulties`, `<topic> concept inventory`, searched through Google Scholar or ERIC |

Sort each finding into exactly one group:

- **difficult** (`DT`): an idea that is hard to understand.
- **tricky** (`T`): a trap, a common mistake, a counter-intuitive result, a look-alike pair that students confuse, a notation or sign-convention clash.
- **forgettable** (`FG`): a detail, step, condition, unit, exception or assumption that students know but leave out.

For each finding record: what it is, why it happens, how to fix or avoid it, the evidence URL, and `basis: RESEARCHED`.

Minimum per lesson:

1. At least 3 distinct pages opened, including at least 1 student discussion and at least 1 educator, examiner or research source.
2. At least 3 findings in total, with at least 1 in each group where the evidence supports it.
3. Each finding tied to something in the lesson (a concept, formula, method or question ID).

If the search finds too little for a narrow topic, widen it once (search the parent topic), then fill the remaining slots by inspecting the note and the provided questions for likely pitfalls. Label those `basis: INFERRED` with `evidence: none`. Never present an inferred pitfall as researched.

## R3. Supplementing a thin or unbalanced note (P11, Tier 2 and Tier 3)

Goal: close each gap recorded at P8 so the student can answer the provided questions and meet every objective.

1. List the gaps first: every concept, formula or method that a question needs and the note lacks (ratings PARTIAL or NONE), every objective with no explanation in the note, and every objective with no question.
2. For each gap, find an explanatory source at the course's level. Order of preference: open textbooks and open courseware, then official documentation or professional bodies, then tutorial sites marked B in approved-sources.md.
3. For procedural gaps, find a worked example as well.
4. Tier 3 only: find at least one article or extended reading for the lesson that connects to its objectives (a textbook chapter, a review article, an official guide, a reputable explainer).
5. Write a `supplement` line for each piece of content brought in. Keep it short and exact: the idea, the formula or steps, and the reference it came from. Mark the gap `CLOSED by REFn`.
6. Re-score (balance-scoring.md section 7).

Supplements never replace the note. Anything brought in from outside is always labelled as outside the lecture note, so the student knows what their lecturer actually taught.

## R4. Similar course questions (P11, and P12 when the bank is short)

Goal: questions from comparable courses that test the same objectives at the same depth and in a similar structure to the user's own assignments.

Search in this order:

1. The user's own institution: `"<institution>" "<course code>" past exam`, `"<course title>" past questions <institution>`.
2. Open courseware exams and problem sets: `site:ocw.mit.edu <topic> exam`, `<topic> problem set solutions site:.edu`, `<course title> final exam pdf`.
3. Exam boards and professional bodies, when the course matches one (see approved-sources.md section C).
4. Forum questions with accepted or highly voted answers: `site:<relevant stackexchange site> <topic>`.
5. Discussion threads about the course's typical exam questions: `<course title> exam what to expect`, `<topic> hardest exam question`.

For each question found record: a paraphrase, URL, type, marks if shown, depth level, the objectives it tests, what it needs, and an answer or solution outline. Keep a question only if it tests one of the lesson's objectives at a level no higher than the target depth. Questions above the target depth are not added to the bank. hone-skills finds its own.

Aim for the same mix of question types and depth as the provided questions. If the user's assignments are structured calculations worth 10 to 20 marks, look for structured calculations, not multiple-choice trivia.

## R5. Recording

Every outside page becomes one `reference` line:

```
L05.reference.REF3: <page title> | url: <full URL> | site: <domain> | list: APPROVED | used.for: difficulty | opened: YES
```

`used.for` is one or more of: objective, difficulty, supplement, question. Number references in the order they are first used. Other lines point to them by ID (`source: REF3`, `evidence: <URL>`).

## R6. When research cannot be done properly

| Problem | What to do |
|---|---|
| Web search is not available in this chat | Do not simulate research. Complete everything that needs no web access, set the lesson `status: RESEARCH-PENDING`, record difficulty findings as INFERRED only, and tell the user plainly that the online research did not run and that study-planner should be run again in a chat with web access. |
| A page will not open or is behind a paywall | Do not use it or cite it. Move to the next source. |
| Nothing relevant is found after the approved list and vetted sources | Record `not found`, note the queries tried in the planner report, and continue. Do not fill the space with invented material. |
| A source looks unreliable | Run the vetting check in approved-sources.md. If it fails, drop it. |
| The topic is local or very specialised (a national law, a local standard, an institution-specific method) | Prefer official local sources (the regulator, the standards body, the institution's own pages) over general sites, and say in the report that outside coverage was limited. |
