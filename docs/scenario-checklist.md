# Scenario checklist (phase 7)

Run by hand in Claude Code, once with the `study-time` MCP server connected and once without it
(disable it with `/mcp`, or remove `.mcp.json` from the installed plugin). Use a made-up course
folder with two lecture PDFs and one assignment. Tick each line in both columns.

| # | Do this | With tools: expect | Without tools: expect |
|---|---|---|---|
| 1 | `/study-planner` in the course folder | `prep_course_folder` runs; lesson 1 planned; "Memory saved"; `memory_write_block` used, no blocks printed | Lesson 1 planned; memory file written by Claude; no blocks printed |
| 2 | `next` | lesson 2 saved with `memory_write_block`, COURSE changed with `memory_patch` (not rewritten) | COURSE and lesson 2 rewritten in the file |
| 3 | `/quiz-me lesson 2` | one line on weak points (none yet); quiz; `record_attempt` after marking; weak-point line in What to do next | quiz and marking as before; nothing stored |
| 4 | `/quiz-me lesson 2` again | about 30% of questions aim at the weak points named; `memory_get` reports `unchanged` parts | as before |
| 5 | `/test-me 8 questions` | blueprint uses `get_weak_points`; `record_attempt kind: test` | as before |
| 6 | `/lesson-summary lesson 1` | summary; `record_activity lesson_summary` | summary |
| 7 | `/progress` | `build_dashboard`; path given; artifact offered, not published; 3-line summary | explains tools are needed; text course status from the memory |
| 8 | `/progress my weak points` | weak-point table | text course status only |
| 9 | ask about another course's lecture in the same chat | STOP-S: start a new chat | STOP-S |
| 10 | edit `study-time-memory.md` to delete an END line, then `/quiz-me lesson 1` | STOP-P naming the damaged block | Claude reads the file; the gate still applies |
| 11 | `/answer <a question from the assignment>` | `memory_search` maps it; `record_activity answer` | maps from the COURSE block |
| 12 | `/study-planner rebuild lesson 1` with web research | pages opened with `web_gather`; references carry `opened: YES` | pages opened with web fetch |
