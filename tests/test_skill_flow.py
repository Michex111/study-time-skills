"""End to end over the MCP server, following the skills' tool steps:
plan (prep, write blocks one lesson at a time, patch COURSE), gate, quiz, summary, dashboard."""

import asyncio
import json
import os
import re
import sys
from pathlib import Path

import pytest

pytest.importorskip("mcp")
from mcp import ClientSession  # noqa: E402
from mcp.client.stdio import StdioServerParameters, stdio_client  # noqa: E402

FIXTURE = (Path(__file__).resolve().parent.parent / "core" / "tests" / "fixtures" / "valid_course.md").read_text(
    encoding="utf-8"
)


def block(name: str) -> str:
    m = re.search(
        rf"===== STUDY-TIME-MEMORY \| BLOCK: {name} \| REV: \d+ =====.*?===== END BLOCK: {name} =====\n",
        FIXTURE,
        re.S,
    )
    return m.group(0)


def first_course_block() -> str:
    """The COURSE block as study-planner writes it at P4: every lesson PENDING, files only indexed."""
    c = block("COURSE").replace("REV: 3", "REV: 1").replace("read: FULL", "read: INDEXED")
    c = re.sub(
        r"(lesson\.index\.L0\d): title: ([^|]+) \|.*",
        r"\1: title: \2 | status: PENDING | rev: 0 | note: not scored | final: not scored | tier: not set | bank: 0 | priority: not set",
        c,
    )
    return c.replace("memory.last.update.reason: continued: L02", "memory.last.update.reason: first analysis")


def call(session, name, args):
    async def go():
        r = await session.call_tool(name, args)
        return json.loads(r.content[0].text)

    return go()


def test_planner_quiz_summary_dashboard(tmp_path):
    folder = tmp_path / "Documents" / "Claude" / "Study Time" / "Probability"
    folder.mkdir(parents=True)
    (folder / "Week1 notes.txt").write_text("Lecture 1: Counting\nPermutations and combinations.\n", encoding="utf-8")
    env = dict(os.environ, STUDY_TIME_HOME=str(tmp_path / "home"), STUDY_TIME_CONFIG=str(tmp_path / "none.json"))
    params = StdioServerParameters(command=sys.executable, args=["-m", "study_time", "mcp"], env=env)

    async def run():
        async with stdio_client(params) as (read, write):
            async with ClientSession(read, write) as s:
                await s.initialize()
                out = {}
                out["prep"] = await call(s, "prep_course_folder", {"folder": str(folder)})
                # P4: first COURSE block; P14: one lesson at a time; P15: patch the changed COURSE lines.
                out["w0"] = await call(
                    s,
                    "memory_write_block",
                    {"memory_path": str(folder), "blocks": first_course_block(), "reason": "first analysis"},
                )
                out["w1"] = await call(
                    s,
                    "memory_write_block",
                    {"memory_path": str(folder), "blocks": block("L01"), "reason": "continued: L01"},
                )
                out["p1"] = await call(
                    s,
                    "memory_patch",
                    {
                        "memory_path": str(folder),
                        "block": "COURSE",
                        "set": {
                            "resource.R01": "file: Week1_Counting.pdf | type: LECTURE-NOTE | covers: L01 | length: 18 slides | read: FULL | note: none"
                        },
                    },
                )
                out["w2"] = await call(
                    s,
                    "memory_write_block",
                    {
                        "memory_path": str(folder),
                        "blocks": block("L02").replace("REV: 2", "REV: 1"),
                        "reason": "continued: L02",
                    },
                )
                bad = (
                    block("L03")
                    if "BLOCK: L03" in FIXTURE
                    else "===== STUDY-TIME-MEMORY | BLOCK: L03 | REV: 1 =====\nL03.title: Random variables\nL03.status: COMPLETE\n===== END BLOCK: L03 ====="
                )
                out["bad"] = await call(s, "memory_write_block", {"memory_path": str(folder), "blocks": bad})
                out["activity_plan"] = await call(
                    s, "record_activity", {"kind": "plan_lesson", "scope": ["L01", "L02"]}
                )
                # A dependent skill's gate and load.
                out["gate"] = await call(s, "memory_validate", {"memory_path": str(folder)})
                out["outline"] = await call(s, "memory_outline", {})
                out["weak0"] = await call(s, "get_weak_points", {"scope": ["L02"]})
                out["load"] = await call(
                    s,
                    "memory_get",
                    {"preset": "quiz", "scope": ["L02"], "omit_fields": ["url", "evidence", "basis", "source"]},
                )
                out["attempt"] = await call(
                    s,
                    "record_attempt",
                    {
                        "kind": "quiz",
                        "format": "MCQ",
                        "channel": "chat",
                        "scope": ["L02"],
                        "items": [
                            {
                                "question_ref": "L02.P2",
                                "objectives": ["O2"],
                                "trouble_items": ["T1"],
                                "correct": False,
                                "error_type": "trap: L02.T1",
                            },
                            {
                                "question_ref": "L02.D2",
                                "objectives": ["O2"],
                                "trouble_items": ["FG1"],
                                "correct": False,
                            },
                            {"question_ref": "L02.P1", "objectives": ["O1"], "correct": True},
                        ],
                    },
                )
                out["summary"] = await call(s, "record_activity", {"kind": "lesson_summary", "scope": ["L02"]})
                out["dash"] = await call(s, "build_dashboard", {"out": str(tmp_path / "site")})
                return out

    o = asyncio.run(run())
    assert o["prep"]["ok"] and o["prep"]["files"][0].startswith("01 01_Week1_notes.txt | LECTURE-NOTE | lecture 1")
    assert o["w0"]["ok"] and o["w0"]["created"] and o["w0"]["errors"] == 0, o["w0"]
    assert o["w1"]["ok"] and o["w1"]["index_synced"] == ["L01"] and "COURSE REV 2" in o["w1"]["written"], o["w1"]
    assert o["p1"]["ok"] and o["p1"]["written"] == ["COURSE REV 3"], o["p1"]
    assert o["w2"]["ok"] and o["w2"]["errors"] == 0, o["w2"]
    assert o["bad"]["ok"] is False and o["bad"]["error"]["code"] == "BLOCK_INVALID"
    text = (folder / "study-time-memory.md").read_text(encoding="utf-8")
    assert (
        "lesson.index.L02: title: Conditional probability | status: COMPLETE | rev: 1 | note: THIN | final: BALANCED-AFTER-SUPPLEMENT | tier: 2 | bank: 5 | priority: HIGH"
        in text
    )
    assert "BLOCK: L03" not in text
    assert len(list((folder / ".study-time" / "backups").glob("*.md"))) == 3
    assert o["gate"]["valid"] and not o["gate"]["damaged"]
    assert "L02 COMPLETE" in o["outline"]["outline"]
    assert o["weak0"]["weak_points"] == []
    assert (
        "L02.tricky.T1" in o["load"]["text"]
        and "evidence:" not in o["load"]["text"]
        and "L01." not in o["load"]["text"]
    )
    a = o["attempt"]
    assert a["score"] == 1 and a["n_questions"] == 3
    assert set(a["changes"]["new"]) >= {"L02.O2"}
    assert a["traps_missed"] == ["L02.FG1", "L02.T1"]
    assert o["summary"]["ok"]
    d = o["dash"]
    assert Path(d["dashboard"]).exists() and d["summary"]["totals"]["quizzes"] == 1
    assert d["summary"]["top_weak_point"].startswith("L02.O2")
    # History never lands in the memory file.
    assert text == (folder / "study-time-memory.md").read_text(encoding="utf-8")
    assert "quiz" not in text.lower().split("course.assessment")[0]


def test_new_memory_for_another_course_is_refused_before_writing(tmp_path):
    from study_time.engine import Engine, ToolError

    prob = tmp_path / "Probability"
    alg = tmp_path / "Algebra"
    prob.mkdir()
    alg.mkdir()
    e = Engine(
        db=str(tmp_path / "db.sqlite"), session_id="chat", config={"one_course_per_chat": True, "keep_backups": 3}
    )
    assert e.memory_write_block(str(prob), first_course_block())["ok"]
    other = (
        first_course_block().replace("Introductory Probability", "Linear Algebra I").replace("STAT 1010", "MATH 1200")
    )
    with pytest.raises(ToolError) as err:
        e.memory_write_block(str(alg), other)
    assert err.value.code == "SESSION_COURSE_MISMATCH"
    assert not (alg / "study-time-memory.md").exists()
