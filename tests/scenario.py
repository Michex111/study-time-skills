"""Scenario data for page and tool tests: two made-up courses, 5 quizzes over 3 weeks, fixed clock.

Mirrors core/tests/scenario.rs so the Python checks see the same numbers.
"""

from __future__ import annotations

import json
import shutil
from pathlib import Path

from study_time import _core

FIXTURES = Path(__file__).resolve().parent.parent / "core" / "tests" / "fixtures"
NOW = "2026-12-01T10:00:00Z"
CFG = json.dumps({"tz_offset_minutes": 0})


def at(m: int, d: int) -> str:
    return f"2026-{m:02d}-{d:02d}T10:00:00Z"


def item(q, objectives, trouble, awarded, total):
    return {
        "question_ref": q,
        "objectives": objectives,
        "trouble_items": trouble,
        "marks_awarded": awarded,
        "marks_total": total,
    }


QUIZZES = [
    (
        at(11, 10),
        [
            item("L01.P1", ["O2"], ["T1"], 0, 1),
            item("L01.P2", ["O1"], [], 1, 1),
            item("L01.X1", ["O2"], ["T1"], 0, 1),
            item("L01.D1", ["O1"], [], 1, 1),
        ],
    ),
    (
        at(11, 13),
        [
            item("L02.P1", ["O1"], ["T1"], 3, 3),
            item("L02.P2", ["O2"], ["T1"], 2, 5),
            item("L02.D1", ["O1"], [], 2, 2),
            item("L02.D2", ["O2"], ["FG1"], 0, 5),
        ],
    ),
    (
        at(11, 18),
        [item("L01.P1", ["O2"], ["T1"], 0, 1), item("L01.D2", ["O2"], ["FG1"], 1, 1), item("L01.P2", ["O1"], [], 1, 1)],
    ),
    (
        at(11, 25),
        [item("L02.P2", ["O2"], ["T1"], 1, 5), item("L02.D2", ["O2"], [], 5, 5), item("L02.P1", ["O1"], ["T1"], 3, 3)],
    ),
    (at(11, 30), [item("L01.P1", ["O2"], ["T1"], 1, 1), item("X1", ["O2"], ["T1"], 1, 1)]),
]


def build(tmp: Path) -> tuple[_core.Core, Path]:
    """Create the database and course folders under tmp; return the core and the db path."""
    prob = tmp / "Documents" / "Claude" / "Study Time" / "Probability"
    alg = tmp / "Documents" / "Claude" / "Study Time" / "Linear Algebra"
    prob.mkdir(parents=True)
    alg.mkdir(parents=True)
    shutil.copy(FIXTURES / "valid_course.md", prob / "study-time-memory.md")
    (alg / "study-time-memory.md").write_text(
        (FIXTURES / "valid_course.md")
        .read_text(encoding="utf-8")
        .replace("Introductory Probability", "Linear Algebra I")
        .replace("STAT 1010", "MATH 1200"),
        encoding="utf-8",
    )
    db = tmp / "study-time.db"
    core = _core.Core(str(db))
    core.index(str(prob / "study-time-memory.md"), organise=False, now=at(11, 1))
    core.index(str(alg / "study-time-memory.md"), organise=False, now=at(11, 1))
    for when, items in QUIZZES:
        payload = {"course_id": "stat-1010", "kind": "quiz", "format": "MCQ", "channel": "chat", "items": items}
        core.record_attempt(json.dumps(payload), session_id="s1", now=when, config_json=CFG)
    for when in (at(11, 29), at(11, 30), at(12, 1)):
        core.record_activity(json.dumps({"course_id": "stat-1010", "kind": "lesson_summary", "scope": ["2"]}), now=when)
    core.record_activity(
        json.dumps({"course_id": "math-1200", "kind": "plan_lesson", "scope": ["L02"]}), now=at(11, 20)
    )
    test = {
        "course_id": "math-1200",
        "kind": "test",
        "format": "MIXED",
        "channel": "chat",
        "items": [item("L01.P1", ["O2"], ["T1"], 2, 3), item("L02.P2", ["O2"], [], 4, 5)],
    }
    core.record_attempt(json.dumps(test), now=at(11, 27), config_json=CFG)
    return core, db


def dashboard_data(core: _core.Core) -> dict:
    data = json.loads(core.dashboard_data(now=NOW, config_json=CFG))
    data["student_name"] = "Test Student"
    return data
