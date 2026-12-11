"""The operations behind every MCP tool and CLI command.

All the real work happens in the Rust core (`study_time._core`). This layer finds paths
and settings, keeps the database copy of a memory file fresh, enforces one course per
chat, and turns core errors into `ToolError`s with a code, a message and a hint.
"""

from __future__ import annotations

import json
import os
import uuid
from datetime import date
from pathlib import Path
from typing import Any

from . import _core, paths

MEMORY_FILE = "study-time-memory.md"


class ToolError(Exception):
    def __init__(self, code: str, message: str, hint: str = "", details: Any = None):
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message
        self.hint = hint
        self.details = details

    def to_dict(self) -> dict[str, Any]:
        err: dict[str, Any] = {"code": self.code, "message": self.message, "hint": self.hint}
        if self.details:
            details = self.details
            # Keep error replies small: only the issues, and at most 25 of them.
            if isinstance(details, dict) and "issues" in details:
                issues = details["issues"]
                details = {k: v for k, v in details.items() if k in ("errors", "warnings", "structural")}
                details["issues"] = [_issue_line(i) for i in issues[:25]]
                if len(issues) > 25:
                    details["more_issues"] = len(issues) - 25
            err["details"] = details
        return {"ok": False, "error": err}


def _issue_line(i: dict[str, Any]) -> str:
    where = " ".join(x for x in (i.get("block") or "", f"line {i['line']}" if i.get("line") else "") if x)
    return f"{i['rule']} {i['severity']}{' ' + where if where else ''}: {i['message']}"


def _call(fn, *args, **kwargs):
    try:
        return fn(*args, **kwargs)
    except _core.StudyTimeError as e:
        code, message, hint, details = (list(e.args) + ["", "", "", ""])[:4]
        try:
            parsed = json.loads(details) if details else None
        except ValueError:
            parsed = None
        raise ToolError(code, message, hint, parsed) from None


def _j(fn, *args, **kwargs):
    return json.loads(_call(fn, *args, **kwargs))


def find_memory_file(path: str | os.PathLike[str]) -> Path:
    """Accept a memory file or a course folder that holds one."""
    p = Path(path).expanduser()
    if p.is_dir():
        candidates = sorted(p.glob("study-time-memory*.md"))
        if not candidates:
            raise ToolError(
                "FILE_NOT_FOUND",
                f"no {MEMORY_FILE} in {p}",
                "Run study-planner first: it creates the memory file next to the course materials.",
            )
        return candidates[0]
    return p


def compact_report(r: dict[str, Any], limit: int = 40) -> dict[str, Any]:
    """A validation report in as few tokens as possible: one line per issue."""
    issues = r.get("issues", [])
    out = {
        "ok": True,
        "valid": r.get("ok", False),
        "errors": r.get("errors", 0),
        "warnings": r.get("warnings", 0),
        "damaged": r.get("structural", False),
        "lessons": r.get("lessons", []),
        "issues": [_issue_line(i) for i in issues[:limit]],
    }
    if len(issues) > limit:
        out["more_issues"] = len(issues) - limit
    return out


class Engine:
    def __init__(
        self,
        db: str | os.PathLike[str] | None = None,
        session_id: str | None = None,
        config: dict[str, Any] | None = None,
        client: str | None = None,
    ):
        self.cfg = config or paths.load_config()
        self.db_path = str(paths.db_path(db)) if str(db) != ":memory:" else ":memory:"
        self.session_id = session_id or os.environ.get("STUDY_TIME_SESSION") or f"chat-{uuid.uuid4().hex[:12]}"
        self.client = client
        self._core: _core.Core | None = None

    # ------------------------------------------------------------------ helpers

    @property
    def core(self) -> _core.Core:
        if self._core is None:
            self._core = _call(_core.Core, self.db_path)
            _call(self._core.session_touch, self.session_id, self.client)
        return self._core

    @property
    def analytics(self) -> str:
        return paths.analytics_config(self.cfg)

    @property
    def keep_backups(self) -> int:
        return int(self.cfg.get("keep_backups", 20))

    def _bind(self, course_id: str) -> dict[str, Any]:
        return _j(self.core.session_check, self.session_id, course_id, bool(self.cfg.get("one_course_per_chat", True)))

    def _refresh(self, course_id: str) -> str | None:
        """Re-index the course's memory file if it changed on disk. Returns a warning, if any."""
        row = next((c for c in _j(self.core.course_list) if c["course_id"] == course_id), None)
        if row is None:
            return None
        path = Path(row["memory_path"])
        if not path.exists():
            return f"The memory file {path} is missing; serving the last indexed copy."
        _j(self.core.index, str(path), organise=False)
        return None

    def resolve_course(
        self, course_id: str | None = None, memory_path: str | None = None, bind: bool = True
    ) -> tuple[str, str | None]:
        """Find the course for a call, keep its index fresh and check this chat's course."""
        warning = None
        if memory_path:
            path = find_memory_file(memory_path)
            known = _j(self.core.course_for_path, str(path))
            if known and course_id and known != course_id:
                raise ToolError(
                    "INVALID_INPUT", f"{memory_path} is course {known}, not {course_id}", "Pass one of them."
                )
            if bind and known:
                self._bind(known)
            out = _j(self.core.index, str(path), organise=False)
            course_id = out["course_id"]
        elif course_id:
            if bind:
                self._bind(course_id)
            warning = self._refresh(course_id)
        else:
            info = _j(self.core.session_info, self.session_id) or {}
            course_id = info.get("course_id")
            if not course_id:
                courses = _j(self.core.course_list)
                if len(courses) == 1:
                    course_id = courses[0]["course_id"]
                else:
                    raise ToolError(
                        "COURSE_REQUIRED",
                        "name the course: pass course_id or memory_path",
                        "Call course_list to see the course IDs."
                        if courses
                        else "No course is indexed yet: run study-planner, then memory_index.",
                    )
            warning = self._refresh(course_id)
        if bind:
            self._bind(course_id)
        return course_id, warning

    # ------------------------------------------------------------------ memory

    def memory_validate(self, memory_path: str | None = None, text: str | None = None) -> dict[str, Any]:
        if text is not None:
            return compact_report(_j(_core.validate_text, text))
        if not memory_path:
            raise ToolError("INVALID_INPUT", "pass memory_path or text", "")
        path = find_memory_file(memory_path)
        if not path.exists():
            raise ToolError("FILE_NOT_FOUND", f"{path} does not exist", "Run study-planner to create the memory.")
        known = _j(self.core.course_for_path, str(path))
        if known:
            self._bind(known)
        out = compact_report(_j(_core.validate_file, str(path)))
        out["memory_path"] = str(path)
        if known:
            out["course_id"] = known
        return out

    def memory_index(self, memory_path: str, force: bool = False, organise: bool = True) -> dict[str, Any]:
        path = find_memory_file(memory_path)
        known = _j(self.core.course_for_path, str(path))
        if known:
            self._bind(known)
        out = _j(self.core.index, str(path), organise=organise, force=force, keep_backups=self.keep_backups)
        self._bind(out["course_id"])
        issues = out.pop("issues", [])
        out["issues"] = [_issue_line(i) for i in issues[:40]]
        out["lessons"] = [f"{x['lesson_id']} {x['status']} rev {x['rev']}: {x['title']}" for x in out["lessons"]]
        return {"ok": True, **out}

    def memory_get(
        self,
        course_id: str | None = None,
        memory_path: str | None = None,
        scope: list[str] | None = None,
        parts: list[str] | None = None,
        preset: str | None = None,
        omit_fields: list[str] | None = None,
        brief: bool = False,
        max_tokens: int | None = None,
        offset: int = 0,
        refresh: bool = False,
    ) -> dict[str, Any]:
        cid, warning = self.resolve_course(course_id, memory_path)
        req = {
            "course_id": cid,
            "scope": scope or [],
            "parts": parts or [],
            "preset": preset,
            "omit_fields": omit_fields or [],
            "brief": brief,
            "max_tokens": max_tokens,
            "offset": offset,
            "refresh": refresh,
        }
        out = _j(self.core.get, json.dumps(req), session_id=self.session_id)
        res: dict[str, Any] = {"ok": True, "course_id": cid, "text": out["text"]}
        for k in ("unchanged", "pending_lessons", "missing"):
            if out[k]:
                res[k] = out[k]
        res["tokens"] = out["tokens_est"]
        if out["tokens_saved"]:
            res["tokens_saved"] = out["tokens_saved"]
        if out["truncated"]:
            res["next_offset"] = out["next_offset"]
            res["note"] = "Budget reached: call again with offset=next_offset for the rest."
        if out.get("note") and "note" not in res:
            res["note"] = out["note"]
        if warning:
            res["warning"] = warning
        return res

    def memory_outline(self, course_id: str | None = None, memory_path: str | None = None) -> dict[str, Any]:
        cid, warning = self.resolve_course(course_id, memory_path)
        res: dict[str, Any] = {"ok": True, "course_id": cid, "outline": _j(self.core.outline, cid)}
        if warning:
            res["warning"] = warning
        return res

    def memory_search(
        self, query: str, course_id: str | None = None, kinds: list[str] | None = None, limit: int = 8
    ) -> dict[str, Any]:
        cid, _ = self.resolve_course(course_id)
        hits = _j(self.core.search, cid, query, kinds or [], limit)
        return {"ok": True, "course_id": cid, "hits": [f"{h['ref']} ({h['kind']}): {h['snippet']}" for h in hits]}

    def _after_write(self, path: Path, out: dict[str, Any]) -> dict[str, Any]:
        idx = _j(self.core.index, str(path), organise=False)
        self._bind(idx["course_id"])
        issues = out.pop("issues", [])
        return {
            "ok": True,
            "course_id": idx["course_id"],
            "memory_path": str(path),
            "created": out["created"],
            "written": [f"{b} REV {r}" for b, r in out["written"]],
            "rev_adjusted": [f"{b}: REV {a} -> {c}" for b, a, c in out["rev_adjusted"]],
            "index_synced": out["index_synced"],
            "backup": out["backup"],
            "errors": out["errors"],
            "warnings": out["warnings"],
            "issues": [_issue_line(i) for i in issues[:30]],
            "blocks_reindexed": idx["blocks_reindexed"],
            "memory_status": idx["memory_status"],
        }

    def memory_write_block(
        self,
        memory_path: str,
        blocks: str,
        reason: str | None = None,
        sync_index: bool = True,
        allow_errors: bool = False,
    ) -> dict[str, Any]:
        p = Path(memory_path).expanduser()
        path = p / MEMORY_FILE if p.is_dir() else p
        known = _j(self.core.course_for_path, str(path)) if path.exists() else None
        if known:
            self._bind(known)
        else:
            self._refuse_new_course(path)
        out = _j(
            _core.write_blocks,
            str(path),
            blocks,
            sync_index=sync_index,
            today=date.today().isoformat(),
            reason=reason,
            allow_errors=allow_errors,
            keep_backups=self.keep_backups,
        )
        return self._after_write(path, out)

    def _refuse_new_course(self, path: Path) -> None:
        """Before a memory is created for a course this chat has not used, check the chat is not bound to another one."""
        if not self.cfg.get("one_course_per_chat", True):
            return
        bound = (_j(self.core.session_info, self.session_id) or {}).get("course_id")
        if bound:
            row = next((c for c in _j(self.core.course_list) if c["course_id"] == bound), None)
            title = row["title"] if row else bound
            raise ToolError(
                "SESSION_COURSE_MISMATCH",
                f"this chat is for {title} ({bound}); a memory for another course at {path.parent} needs its own chat",
                "Tell the user: one course per chat keeps each chat's context small and focused. Start a new chat for the other course and ask there.",
                {"bound_course": bound, "requested_path": str(path)},
            )

    def memory_patch(
        self,
        memory_path: str,
        block: str,
        set: dict[str, str] | None = None,  # noqa: A002 - mirrors the tool argument
        remove: list[str] | None = None,
        reason: str | None = None,
        allow_errors: bool = False,
    ) -> dict[str, Any]:
        path = find_memory_file(memory_path)
        known = _j(self.core.course_for_path, str(path))
        if known:
            self._bind(known)
        pairs = [[k, str(v)] for k, v in (set or {}).items()]
        out = _j(
            _core.patch_block,
            str(path),
            block.upper() if block.lower() == "course" else block,
            json.dumps(pairs),
            remove or [],
            today=date.today().isoformat(),
            reason=reason,
            allow_errors=allow_errors,
            keep_backups=self.keep_backups,
        )
        return self._after_write(path, out)

    def memory_organise(self, memory_path: str) -> dict[str, Any]:
        path = find_memory_file(memory_path)
        out = _j(_core.organise, str(path), keep_backups=self.keep_backups)
        return {
            "ok": True,
            "changed": out["changed"],
            "backup": out["backup"],
            "blocks": [f"{b} REV {r}" for b, r in out["organised"]["blocks"]],
            "dropped": [f"{b} REV {r}" for b, r in out["organised"]["dropped"]],
        }

    def memory_split(self, memory_path: str, out_dir: str | None = None) -> dict[str, Any]:
        path = find_memory_file(memory_path)
        dest = Path(out_dir) if out_dir else path.parent
        return {"ok": True, "courses": _j(_core.split, str(path), str(dest), keep_backups=self.keep_backups)}

    # ------------------------------------------------------------------ courses and session

    def course_list(self) -> dict[str, Any]:
        info = _j(self.core.session_info, self.session_id) or {}
        return {"ok": True, "this_chat_course": info.get("course_id"), "courses": _j(self.core.course_list)}

    def course_status(self, course_id: str | None = None) -> dict[str, Any]:
        cid, warning = self.resolve_course(course_id)
        out = {"ok": True, **_j(self.core.course_status, cid)}
        if warning:
            out["warning"] = warning
        return out

    def session_status(self) -> dict[str, Any]:
        info = _j(self.core.session_info, self.session_id) or {}
        return {
            "ok": True,
            **info,
            "one_course_per_chat": bool(self.cfg.get("one_course_per_chat", True)),
        }

    def session_reset_delta(self) -> dict[str, Any]:
        n = _call(self.core.session_forget, self.session_id)
        return {"ok": True, "forgotten_parts": n, "note": "The next memory_get calls send everything again."}

    # ------------------------------------------------------------------ history

    def record_activity(
        self,
        kind: str,
        course_id: str | None = None,
        scope: list[str] | None = None,
        meta: dict[str, Any] | None = None,
    ) -> dict[str, Any]:
        cid = None
        if course_id or kind not in ("dashboard",):
            cid, _ = self.resolve_course(course_id)
        payload = {"course_id": cid, "kind": kind, "scope": scope or [], "meta": meta or {}}
        return {"ok": True, **_j(self.core.record_activity, json.dumps(payload), session_id=self.session_id)}

    def record_attempt(
        self,
        kind: str,
        items: list[dict[str, Any]],
        course_id: str | None = None,
        format: str | None = None,  # noqa: A002
        channel: str | None = None,
        scope: list[str] | None = None,
        meta: dict[str, Any] | None = None,
    ) -> dict[str, Any]:
        cid, _ = self.resolve_course(course_id)
        payload = {
            "course_id": cid,
            "kind": kind,
            "format": format,
            "channel": channel,
            "items": items,
            "scope": scope or [],
            "meta": meta or {},
        }
        out = _j(self.core.record_attempt, json.dumps(payload), session_id=self.session_id, config_json=self.analytics)
        out["weak_points"] = [_weak_line(w) for w in out["weak_points"]]
        return {"ok": True, **out}

    def get_weak_points(
        self, course_id: str | None = None, scope: list[str] | None = None, limit: int = 10, all_courses: bool = False
    ) -> dict[str, Any]:
        cid = None if all_courses else self.resolve_course(course_id)[0]
        lessons = scope or []
        wps = _j(self.core.weak_points, cid, lessons, limit, config_json=self.analytics)
        return {
            "ok": True,
            "course_id": cid,
            "weak_points": [_weak_line(w) for w in wps],
            "target_share": self.cfg.get("weak_point_share", 0.3),
            "detail": wps,
        }

    def get_history(
        self,
        course_id: str | None = None,
        kind: str | None = None,
        since: str | None = None,
        limit: int = 20,
        all_courses: bool = False,
    ) -> dict[str, Any]:
        cid = None if all_courses else self.resolve_course(course_id)[0]
        return {"ok": True, "course_id": cid, "history": _j(self.core.history, cid, kind, since, limit)}

    def get_progress(self, course_id: str | None = None, scope: list[str] | None = None) -> dict[str, Any]:
        cid, _ = self.resolve_course(course_id)
        return {"ok": True, **_j(self.core.progress, cid, scope or [], config_json=self.analytics)}

    def due_reviews(self, course_id: str | None = None, limit: int = 20, all_courses: bool = False) -> dict[str, Any]:
        cid = None if all_courses else self.resolve_course(course_id)[0]
        return {"ok": True, "course_id": cid, "due": _j(self.core.due_reviews, cid, limit, config_json=self.analytics)}

    def dashboard_data(self) -> dict[str, Any]:
        data = _j(self.core.dashboard_data, config_json=self.analytics)
        data["student_name"] = self.cfg.get("student_name") or ""
        return data

    # ------------------------------------------------------------------ pages, prep, flashcards, web

    def build_dashboard(self, out: str | None = None) -> dict[str, Any]:
        from .dashboard.render import build_site

        data = self.dashboard_data()
        files = build_site(data, paths.site_dir(out))
        files["summary"] = _dashboard_summary(data)
        try:
            _j(self.core.record_activity, json.dumps({"kind": "dashboard", "scope": []}), session_id=self.session_id)
        except ToolError:
            pass
        return {"ok": True, **files}

    def prep_course_folder(self, folder: str, force: bool = False) -> dict[str, Any]:
        from .prep import prep_folder

        return {"ok": True, **prep_folder(Path(folder), force=force)}

    def export_flashcards(
        self,
        course_id: str | None = None,
        scope: list[str] | None = None,
        format: str = "anki",  # noqa: A002
        weak_only: bool = False,
        out: str | None = None,
    ) -> dict[str, Any]:
        from .flashcards import export

        cid, _ = self.resolve_course(course_id)
        res = export(self, cid, scope or [], format, weak_only, Path(out) if out else None)
        payload = {
            "course_id": cid,
            "kind": "flashcards_export",
            "scope": scope or [],
            "meta": {"format": format, "cards": res["cards"]},
        }
        _j(self.core.record_activity, json.dumps(payload), session_id=self.session_id)
        return {"ok": True, **res}

    def web_gather(
        self,
        urls: list[str],
        keywords: list[str] | None = None,
        max_tokens_per_page: int = 1200,
        course_id: str | None = None,
        lesson_id: str | None = None,
        refresh: bool = False,
        section: int | None = None,
    ) -> dict[str, Any]:
        from .web import gather

        cid = None
        if course_id:
            cid, _ = self.resolve_course(course_id)
        res = gather(self, urls, keywords or [], max_tokens_per_page, refresh=refresh, section=section)
        if cid:
            payload = {
                "course_id": cid,
                "kind": "web_research",
                "scope": [lesson_id] if lesson_id else [],
                "meta": {"urls": [p["url"] for p in res["pages"] if p.get("ok")]},
            }
            _j(self.core.record_activity, json.dumps(payload), session_id=self.session_id)
        return {"ok": True, **res}


def _dashboard_summary(d: dict[str, Any]) -> dict[str, Any]:
    """The few numbers a reply needs, so the model does not have to open the page."""
    t, s = d.get("totals", {}), d.get("streaks", {})
    rated = [c for c in d.get("courses", []) if c.get("mastery") is not None]
    weakest = min(rated, key=lambda c: c["mastery"]) if rated else None
    wps = d.get("weak_points", [])
    return {
        "streak": {"current": s.get("current", 0), "longest": s.get("longest", 0)},
        "totals": {
            k: t.get(k)
            for k in ("quizzes", "tests", "hone_sessions", "questions_answered", "average_percent", "summaries")
        },
        "weakest_course": (
            {"title": weakest["summary"]["title"], "mastery": weakest["mastery"]}
            if weakest
            else "not enough quiz data yet"
        ),
        "top_weak_point": _weak_line(wps[0]) if wps else None,
        "due_today": len(d.get("due", [])),
    }


def _weak_line(w: dict[str, Any]) -> str:
    m = "not enough data" if w.get("mastery") is None else f"mastery {w['mastery']:.2f}"
    kind = w.get("item_kind") or w.get("kind")
    trend = f", {w['trend']}" if w.get("trend") else ""
    misses = f", missed {w['recent_misses']} of last 5" if w.get("recent_misses") else ""
    title = w.get("lesson_title") or w.get("lesson_id")
    return f"{w['target_ref']} [{kind}] {w.get('text') or ''} ({title}; {m}, {w['evidence_n']} answers{misses}{trend}) -> {w['suggestion']}"
