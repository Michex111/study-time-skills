"""The Study Time MCP server (stdio). Start it with `study-time mcp`.

Every tool returns compact JSON text. Errors come back as
`{"ok": false, "error": {"code", "message", "hint"}}`, never as stack traces.
"""

from __future__ import annotations

import json
import os
from typing import Annotated, Any, Literal

from pydantic import Field

from .engine import Engine, ToolError

try:  # mcp 2.x
    from mcp.server.mcpserver import MCPServer as _Server
except ImportError:  # mcp 1.x
    from mcp.server.fastmcp import FastMCP as _Server  # type: ignore[no-redef]

INSTRUCTIONS = """Study Time tools for the Study Time skills. Rules:
1. One course per chat. This chat binds to the first course it uses; a call for another course fails with SESSION_COURSE_MISMATCH: tell the user to start a new chat for that course.
2. Read memory sparingly: memory_outline first, then memory_get with a preset or exact parts and items. Parts listed in `unchanged` were already sent in this chat: reuse them (refresh=true only if they are no longer in view).
3. The memory file is read-only except for study-planner, which saves with memory_write_block (whole new blocks) or memory_patch (a few keys). History is stored in the database by record_attempt and record_activity, never in the memory file.
4. Never print memory blocks or item codes to the user."""

mcp = _Server("study-time", instructions=INSTRUCTIONS)
_engine: Engine | None = None


def engine() -> Engine:
    global _engine
    if _engine is None:
        _engine = Engine(client="mcp")
    return _engine


def _run(fn, **kwargs) -> str:
    try:
        result: Any = fn(**kwargs)
    except ToolError as e:
        result = e.to_dict()
    except FileNotFoundError as e:
        result = ToolError("FILE_NOT_FOUND", str(e), "Check the path.").to_dict()
    except Exception as e:  # noqa: BLE001 - tools never return stack traces
        result = ToolError(
            "INTERNAL", f"{type(e).__name__}: {e}", "Retry once; if it fails again, report it."
        ).to_dict()
    return json.dumps(result, ensure_ascii=False, separators=(",", ":"), default=str)


def tool(fn):
    return mcp.tool(structured_output=False)(fn)


Path_ = Annotated[str, Field(description="Path to study-time-memory.md or the course folder that holds it")]
CourseId = Annotated[str | None, Field(description="Course ID from course_list. Omit to use this chat's course")]
Scope = Annotated[
    list[str] | None, Field(description="Lessons ('L05', '5'), items ('L05.T1'), 'COURSE', 'planned' or 'all'")
]


# ---------------------------------------------------------------- memory


@tool
def memory_validate(memory_path: Path_) -> str:
    """Check a memory file against schema v1 (the gate at G1). Returns valid, error and warning counts and one line per rule broken. damaged=true means a block is half-written: do not trust the memory."""
    return _run(engine().memory_validate, memory_path=memory_path)


@tool
def memory_index(memory_path: Path_, force: bool = False) -> str:
    """Validate, organise (with a backup) and index a memory file. Returns course_id, lesson statuses and issues. Run after saving the memory without memory_write_block."""
    return _run(engine().memory_index, memory_path=memory_path, force=force)


@tool
def memory_outline(
    course_id: CourseId = None, memory_path: Annotated[str | None, Field(description="Memory file or folder")] = None
) -> str:
    """Compact course overview (about 100 tokens): lessons with status, verdict, priority, bank size and item counts. Call this before memory_get."""
    return _run(engine().memory_outline, course_id=course_id, memory_path=memory_path)


@tool
def memory_get(
    course_id: CourseId = None,
    memory_path: Annotated[str | None, Field(description="Memory file or folder, instead of course_id")] = None,
    scope: Scope = None,
    parts: Annotated[
        list[str] | None,
        Field(
            description="Lesson parts: meta, objectives, concepts, definitions, formulas, methods, examples, emphasis, "
            "difficult, tricky, forgettable, trouble, content, questions (or questions.P/X/D), gaps, supplements, "
            "references, scores, all. COURSE parts: course, objectives, assessment, resources, index, difficulties, gaps, references"
        ),
    ] = None,
    preset: Annotated[
        Literal[
            "outline",
            "gate",
            "quiz",
            "test",
            "hone",
            "summary",
            "course-summary",
            "breakdown",
            "answer",
            "flashcards",
            "planner",
        ]
        | None,
        Field(description="Parts chosen for a skill step"),
    ] = None,
    omit_fields: Annotated[
        list[str] | None, Field(description="Fields to drop, e.g. ['url','evidence','source']")
    ] = None,
    brief: Annotated[bool, Field(description="Item titles only")] = False,
    max_tokens: Annotated[int | None, Field(description="Budget; continue with offset=next_offset")] = None,
    offset: int = 0,
    refresh: Annotated[bool, Field(description="Resend parts already sent in this chat")] = False,
) -> str:
    """Read only the memory lines a step needs, as `key: value` lines under `## <block> (REV n)` headings. Default scope: planned lessons."""
    return _run(
        engine().memory_get,
        course_id=course_id,
        memory_path=memory_path,
        scope=scope,
        parts=parts,
        preset=preset,
        omit_fields=omit_fields,
        brief=brief,
        max_tokens=max_tokens,
        offset=offset,
        refresh=refresh,
    )


@tool
def memory_search(
    query: str,
    course_id: CourseId = None,
    kinds: Annotated[list[str] | None, Field(description="e.g. ['question','tricky','concept']")] = None,
    limit: int = 8,
) -> str:
    """Full-text search over the course content. Returns item references with snippets, best first (use it to map a question to lessons)."""
    return _run(engine().memory_search, query=query, course_id=course_id, kinds=kinds, limit=limit)


@tool
def memory_write_block(
    memory_path: Annotated[str, Field(description="study-time-memory.md path or course folder (created if missing)")],
    blocks: Annotated[str, Field(description="One or more whole blocks, each with its header and END line")],
    reason: Annotated[str | None, Field(description="memory.last.update.reason, e.g. 'continued: L04'")] = None,
    allow_errors: bool = False,
) -> str:
    """study-planner only. Save whole new blocks without resending the rest of the memory. REVs are raised if needed; the COURSE lesson.index, memory.status and last update are kept in step; backup first; then re-indexed. Blocks with ERRORs are refused unless allow_errors."""
    return _run(
        engine().memory_write_block, memory_path=memory_path, blocks=blocks, reason=reason, allow_errors=allow_errors
    )


@tool
def memory_patch(
    memory_path: Path_,
    block: Annotated[str, Field(description="COURSE or a lesson ID such as L05")],
    set: Annotated[
        dict[str, str] | None, Field(description="Keys to set or add; lesson keys may omit the 'L05.' prefix")
    ] = None,  # noqa: A002
    remove: Annotated[list[str] | None, Field(description="Keys to remove")] = None,
    reason: str | None = None,
    allow_errors: bool = False,
) -> str:
    """study-planner only. Change a few keys of one block; the whole block is rewritten as REV+1 on disk (backup first)."""
    return _run(
        engine().memory_patch,
        memory_path=memory_path,
        block=block,
        set=set,
        remove=remove,
        reason=reason,
        allow_errors=allow_errors,
    )


@tool
def memory_split(
    memory_path: Path_,
    out_dir: Annotated[
        str | None, Field(description="Where to write <course>/study-time-memory.md (default: beside the file)")
    ] = None,
) -> str:
    """Split a memory file that holds several courses (rule R1.17) into one memory per course folder. The original is backed up."""
    return _run(engine().memory_split, memory_path=memory_path, out_dir=out_dir)


# ---------------------------------------------------------------- courses and session


@tool
def course_list() -> str:
    """List indexed courses with progress, memory status and this chat's course."""
    return _run(engine().course_list)


@tool
def course_status(course_id: CourseId = None) -> str:
    """A course's lesson table (planned or not, balance verdict, priority, bank size, mastery, last practised), open gaps, resources and top difficulties."""
    return _run(engine().course_status, course_id=course_id)


@tool
def session_status() -> str:
    """This chat's course, tokens served and tokens saved by delta reads."""
    return _run(engine().session_status)


@tool
def session_reset_delta() -> str:
    """Forget what memory_get already sent in this chat (after the chat was compacted)."""
    return _run(engine().session_reset_delta)


# ---------------------------------------------------------------- history


@tool
def record_activity(
    kind: Annotated[
        Literal[
            "lesson_summary",
            "summarise",
            "course_summary",
            "breakdown",
            "answer",
            "plan_lesson",
            "flashcards_export",
            "web_research",
        ],
        Field(description="The skill run"),
    ],
    course_id: CourseId = None,
    scope: Annotated[list[str] | None, Field(description="Lesson IDs covered")] = None,
    meta: Annotated[dict[str, Any] | None, Field(description="Small extras, e.g. {'parts': 2}")] = None,
) -> str:
    """Log a skill run for the dashboard (summaries, breakdown, answer, planning)."""
    return _run(engine().record_activity, kind=kind, course_id=course_id, scope=scope, meta=meta)


@tool
def record_attempt(
    kind: Literal["quiz", "test", "hone"],
    items: Annotated[
        list[dict[str, Any]],
        Field(
            description="One per question: question_ref ('L05.P1', or omit for a new question with question_text), lesson_id, "
            "objectives (['O2'] or ['L05.O2']), trouble_items (['T1','FG1'] that it tested), correct (bool) or "
            "marks_awarded + marks_total, error_type, technique (hone), level, user_answer_excerpt (short)"
        ),
    ],
    course_id: CourseId = None,
    format: Literal["MCQ", "THEORY", "MIXED"] | None = None,  # noqa: A002
    channel: Literal["quiz_window", "chat"] | None = None,
    scope: Annotated[list[str] | None, Field(description="Lessons covered")] = None,
) -> str:
    """After marking a quiz, test or hone-skills set: store every question's result. Returns the score, results by objective, traps missed, the top weak points and how they changed."""
    return _run(
        engine().record_attempt,
        kind=kind,
        items=items,
        course_id=course_id,
        format=format,
        channel=channel,
        scope=scope,
    )


@tool
def get_weak_points(course_id: CourseId = None, scope: Scope = None, limit: int = 8) -> str:
    """Ranked weak points (objectives and traps) with mastery, evidence and a suggested next step. Use at the blueprint step."""
    return _run(engine().get_weak_points, course_id=course_id, scope=scope, limit=limit)


@tool
def get_history(
    course_id: CourseId = None,
    kind: str | None = None,
    since: Annotated[str | None, Field(description="RFC 3339 time, e.g. 2026-11-01T00:00:00Z")] = None,
    limit: int = 20,
    all_courses: bool = False,
) -> str:
    """Past quizzes, tests and other activity, newest first."""
    return _run(engine().get_history, course_id=course_id, kind=kind, since=since, limit=limit, all_courses=all_courses)


@tool
def get_progress(course_id: CourseId = None, scope: Scope = None) -> str:
    """Mastery per lesson and objective with trend labels (null mastery means not enough data)."""
    return _run(engine().get_progress, course_id=course_id, scope=scope)


@tool
def due_reviews(course_id: CourseId = None, limit: int = 20, all_courses: bool = False) -> str:
    """Objectives and traps due for review today (spaced repetition)."""
    return _run(engine().due_reviews, course_id=course_id, limit=limit, all_courses=all_courses)


# ---------------------------------------------------------------- pages, prep, flashcards, web


@tool
def build_dashboard(
    out: Annotated[str | None, Field(description="Output folder (default: the user data folder)")] = None,
) -> str:
    """Write the dashboard (index.html) and every course's progress page. Self-contained HTML, works offline. Returns the file paths."""
    return _run(engine().build_dashboard, out=out)


@tool
def prep_course_folder(
    folder: Annotated[str, Field(description="Folder with the course's PDFs, slides and documents")],
    force: bool = False,
) -> str:
    """Extract clean text from PDF, PPTX, DOCX, TXT and MD into .study-time/prep/NN_<name>.txt with manifest.json (type guess, lecture number, pages, read status). Unchanged files are reused. Originals are never modified."""
    return _run(engine().prep_course_folder, folder=folder, force=force)


@tool
def export_flashcards(
    course_id: CourseId = None,
    scope: Scope = None,
    format: Literal["anki", "anki-apkg", "quizlet"] = "anki",  # noqa: A002
    weak_only: bool = False,
    out: str | None = None,
) -> str:
    """Export question banks, traps, easy-to-forget items and formulas as Anki CSV (or .apkg) or a Quizlet TSV."""
    return _run(
        engine().export_flashcards, course_id=course_id, scope=scope, format=format, weak_only=weak_only, out=out
    )


@tool
def web_gather(
    urls: Annotated[list[str], Field(description="Pages to read (find them with web search first)")],
    keywords: Annotated[list[str] | None, Field(description="Keep the sections that mention these")] = None,
    max_tokens_per_page: int = 1200,
    course_id: CourseId = None,
    lesson_id: str | None = None,
    refresh: bool = False,
    section: Annotated[int | None, Field(description="Read one more section of a cached page by number")] = None,
) -> str:
    """Research helper: fetch pages, keep only the readable text (focused on keywords, within a token budget), check them against the approved and do-not-use source lists, cache them, and return a ready reference line for each opened page."""
    return _run(
        engine().web_gather,
        urls=urls,
        keywords=keywords,
        max_tokens_per_page=max_tokens_per_page,
        course_id=course_id,
        lesson_id=lesson_id,
        refresh=refresh,
        section=section,
    )


def main() -> None:
    os.environ.setdefault("PYTHONIOENCODING", "utf-8")
    mcp.run()


if __name__ == "__main__":
    main()
