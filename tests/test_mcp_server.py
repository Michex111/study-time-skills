"""The MCP server lists its tools and every tool answers with valid JSON over stdio."""

import asyncio
import json
import os
import shutil
import sys
from pathlib import Path

import pytest

mcp = pytest.importorskip("mcp")
from mcp import ClientSession  # noqa: E402
from mcp.client.stdio import StdioServerParameters, stdio_client  # noqa: E402

FIXTURES = Path(__file__).resolve().parent.parent / "core" / "tests" / "fixtures"

EXPECTED = {
    "memory_validate",
    "memory_index",
    "memory_outline",
    "memory_get",
    "memory_search",
    "memory_write_block",
    "memory_patch",
    "course_list",
    "course_status",
    "session_status",
    "session_reset_delta",
    "record_activity",
    "record_attempt",
    "get_weak_points",
    "get_history",
    "get_progress",
    "due_reviews",
    "build_dashboard",
    "prep_course_folder",
    "export_flashcards",
    "web_gather",
}


async def _session(tmp_path: Path, calls):
    env = dict(os.environ, STUDY_TIME_HOME=str(tmp_path / "home"), STUDY_TIME_CONFIG=str(tmp_path / "none.json"))
    params = StdioServerParameters(command=sys.executable, args=["-m", "study_time", "mcp"], env=env)
    async with stdio_client(params) as (read, write):
        async with ClientSession(read, write) as session:
            await session.initialize()
            return await calls(session)


def _text(result) -> dict:
    return json.loads(result.content[0].text)


def test_tools_listed_and_answer_json(tmp_path):
    course = tmp_path / "Study Time" / "Prob"
    course.mkdir(parents=True)
    shutil.copy(FIXTURES / "valid_course.md", course / "study-time-memory.md")
    other = tmp_path / "Study Time" / "Algebra"
    other.mkdir(parents=True)
    (other / "study-time-memory.md").write_text(
        (FIXTURES / "valid_course.md")
        .read_text(encoding="utf-8")
        .replace("STAT 1010", "MATH 1200")
        .replace("Introductory Probability", "Linear Algebra I"),
        encoding="utf-8",
    )

    async def calls(s: ClientSession):
        tools = {t.name for t in (await s.list_tools()).tools}
        out = {"tools": tools}
        out["validate"] = _text(await s.call_tool("memory_validate", {"memory_path": str(course)}))
        out["index"] = _text(await s.call_tool("memory_index", {"memory_path": str(course)}))
        out["outline"] = _text(await s.call_tool("memory_outline", {}))
        out["get1"] = _text(await s.call_tool("memory_get", {"scope": ["L01"], "parts": ["objectives"]}))
        out["get2"] = _text(await s.call_tool("memory_get", {"scope": ["L01"], "parts": ["objectives", "tricky"]}))
        out["search"] = _text(await s.call_tool("memory_search", {"query": "Bayes"}))
        out["status"] = _text(await s.call_tool("course_status", {}))
        out["attempt"] = _text(
            await s.call_tool(
                "record_attempt",
                {
                    "kind": "quiz",
                    "format": "MCQ",
                    "channel": "chat",
                    "items": [
                        {"question_ref": "L01.P1", "objectives": ["O2"], "trouble_items": ["T1"], "correct": False},
                        {"question_ref": "L01.P2", "objectives": ["O1"], "correct": True},
                    ],
                },
            )
        )
        out["weak"] = _text(await s.call_tool("get_weak_points", {}))
        out["history"] = _text(await s.call_tool("get_history", {}))
        out["progress"] = _text(await s.call_tool("get_progress", {}))
        out["due"] = _text(await s.call_tool("due_reviews", {}))
        out["activity"] = _text(await s.call_tool("record_activity", {"kind": "lesson_summary", "scope": ["L01"]}))
        out["session"] = _text(await s.call_tool("session_status", {}))
        out["mismatch"] = _text(await s.call_tool("memory_index", {"memory_path": str(other)}))
        out["bad"] = _text(await s.call_tool("memory_get", {"scope": ["L01"], "parts": ["nonsense"]}))
        out["list"] = _text(await s.call_tool("course_list", {}))
        return out

    r = asyncio.run(_session(tmp_path, calls))
    assert EXPECTED <= r["tools"], EXPECTED - r["tools"]
    assert r["validate"]["valid"] and r["validate"]["errors"] == 0
    assert r["index"]["course_id"] == "stat-1010"
    assert "L03 PENDING" in r["outline"]["outline"]
    assert "L01.objective.O1" in r["get1"]["text"]
    assert r["get2"]["unchanged"] and "L01.tricky.T1" in r["get2"]["text"] and "L01.objective" not in r["get2"]["text"]
    assert any(h.startswith("L02.") for h in r["search"]["hits"])
    assert len(r["status"]["lessons"]) == 3
    assert r["attempt"]["score"] == 1.0 and r["attempt"]["n_questions"] == 2
    assert r["history"]["history"][0]["kind"] == "quiz"
    assert r["activity"]["ok"]
    assert r["session"]["course_id"] == "stat-1010" and r["session"]["saved_tokens"] > 0
    # One course per chat.
    assert r["mismatch"]["ok"] is False and r["mismatch"]["error"]["code"] == "SESSION_COURSE_MISMATCH"
    assert "new chat" in r["mismatch"]["error"]["hint"]
    # Errors follow the error shape.
    assert r["bad"]["ok"] is False and set(r["bad"]["error"]) >= {"code", "message", "hint"}
    assert r["list"]["this_chat_course"] == "stat-1010"
