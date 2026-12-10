"""Render the dashboard (index.html) and one progress page per course.

Pages are static HTML: CSS and JS are inline, data is embedded as JSON, charts are
inline SVG drawn by small hand-written JS. No CDN and no network calls, so a page
works offline and can be published as a Claude artifact unchanged. The key tables
are also rendered server-side, so the page reads correctly even without JS.
"""

from __future__ import annotations

import json
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from jinja2 import Environment, FileSystemLoader, select_autoescape

HERE = Path(__file__).resolve().parent

KIND_LABEL = {
    "quiz": "quiz",
    "test": "test",
    "hone": "hone-skills set",
    "lesson_summary": "lesson summary",
    "summarise": "summary",
    "course_summary": "course summary",
    "breakdown": "breakdown",
    "answer": "answer",
    "plan_lesson": "lesson plan",
    "flashcards_export": "flashcard export",
    "dashboard": "dashboard",
    "prep": "course folder prep",
    "web_research": "web research",
}


def lesson_words(scope: list[str] | None) -> str:
    """['L01','L02','L03'] -> 'lectures 1 to 3'; ['L05'] -> 'Lesson 5'."""
    if isinstance(scope, str):
        scope = [scope]
    nums = []
    for s in scope or []:
        digits = "".join(c for c in str(s) if c.isdigit())
        if digits:
            nums.append(int(digits))
    nums = sorted(set(nums))
    if not nums:
        return ""
    if len(nums) == 1:
        return f"Lesson {nums[0]}"
    if nums == list(range(nums[0], nums[-1] + 1)):
        return f"lessons {nums[0]} to {nums[-1]}"
    return "lessons " + ", ".join(str(n) for n in nums)


def _num(x: float) -> str:
    return f"{x:g}"


def describe(a: dict[str, Any]) -> str:
    """One feed line, e.g. 'Took quiz on Lesson 5: 7/10'."""
    kind = a.get("kind", "")
    where = lesson_words(a.get("scope"))
    att = a.get("attempt")
    if kind in ("quiz", "test", "hone") and att:
        verb = {"quiz": "Took quiz", "test": "Took practice test", "hone": "Did hone-skills set"}[kind]
        on = f" on {where}" if where else ""
        return f"{verb}{on}: {_num(att['score'])}/{_num(att['max_score'])} ({att['percent']:g}%)"
    if kind == "plan_lesson":
        return f"Planned {where}" if where else "Planned a lesson"
    if kind in ("lesson_summary", "summarise", "course_summary"):
        label = KIND_LABEL[kind]
        return f"Requested {label}: {where}" if where else f"Requested {label}"
    if kind == "breakdown":
        return "Requested course breakdown"
    if kind == "answer":
        return f"Asked a question on {where}" if where else "Asked a question"
    if kind == "flashcards_export":
        meta = a.get("meta") or {}
        return f"Exported {meta.get('cards', '')} flashcards ({meta.get('format', 'anki')})".replace("  ", " ")
    if kind == "web_research":
        return f"Researched {where} online" if where else "Researched online"
    return KIND_LABEL.get(kind, kind).capitalize()


VERDICT_STATUS = {
    "BALANCED": ("good", "✓"),
    "BALANCED-AFTER-SUPPLEMENT": ("good", "✓"),
    "OPEN-GAP": ("serious", "!"),
    "UNBALANCED": ("warning", "▲"),
}


def _env() -> Environment:
    env = Environment(
        loader=FileSystemLoader(str(HERE / "templates")),
        autoescape=select_autoescape(["html"]),
        trim_blocks=True,
        lstrip_blocks=True,
    )
    env.filters["pct"] = lambda x: "–" if x is None else f"{round(x * 100)}%"
    env.filters["date"] = lambda s: (s or "")[:10]
    env.filters["lesson_words"] = lesson_words
    env.globals["verdict_status"] = lambda v: VERDICT_STATUS.get(v or "", ("neutral", "·"))
    return env


def _static(name: str) -> str:
    return (HERE / "static" / name).read_text(encoding="utf-8")


def _embed(data: Any) -> str:
    # Safe inside <script type="application/json">.
    return json.dumps(data, ensure_ascii=False, separators=(",", ":"), default=str).replace("</", "<\\/")


def prepare(data: dict[str, Any]) -> dict[str, Any]:
    """Add presentation fields (feed text, course numbering) without changing any number."""
    data = dict(data)
    for a in data.get("feed", []):
        a["text"] = describe(a)
    data["course_titles"] = {c["course_id"]: c["summary"]["title"] for c in data.get("courses", [])}
    for i, c in enumerate(data.get("courses", [])):
        c["slot"] = (i % 8) + 1
        c["page"] = f"course/{c['course_id']}.html"
    try:
        gen = datetime.fromisoformat(data["generated_at"].replace("Z", "+00:00"))
    except (KeyError, ValueError):
        gen = datetime.now(timezone.utc)
    data["generated_local"] = gen.astimezone().strftime("%Y-%m-%d %H:%M")
    return data


def render_pages(data: dict[str, Any], live: bool = False) -> dict[str, str]:
    """Return {relative path: html} for the dashboard and every course page."""
    data = prepare(data)
    env = _env()
    common = {"css": _static("style.css"), "js": _static("app.js"), "live": live}
    pages = {
        "index.html": env.get_template("index.html").render(
            d=data, data_json=_embed(data), page="dashboard", root="", **common
        )
    }
    for c in data.get("courses", []):
        pages[c["page"]] = env.get_template("course.html").render(
            d=data, c=c, data_json=_embed({**data, "focus_course": c["course_id"]}), page="course", root="../", **common
        )
    return pages


def build_site(data: dict[str, Any], out: Path, live: bool = False) -> dict[str, Any]:
    out.mkdir(parents=True, exist_ok=True)
    written = []
    for rel, html in render_pages(data, live=live).items():
        p = out / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        tmp = p.with_suffix(".html.tmp")
        tmp.write_text(html, encoding="utf-8")
        tmp.replace(p)
        written.append(str(p))
    return {"dashboard": str(out / "index.html"), "course_pages": written[1:], "out": str(out)}
