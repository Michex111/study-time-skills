"""study-time: the command line for people and for testing.

study-time validate <memory>        check a memory file (exit 1 on ERROR)
study-time index <memory>           validate, organise and index
study-time organise <memory>        rewrite in canonical form (backup first)
study-time split <memory> [out]     split a combined multi-course file
study-time status [course]          lesson table, open gaps, resources
study-time get [course] ...         token-efficient memory read
study-time history [course]         past attempts and activity
study-time weak [course]            ranked weak points
study-time dashboard [--out DIR]    write the dashboard and progress pages
study-time serve [--port N]         live dashboard on 127.0.0.1
study-time prep <folder>            extract course files to clean text
study-time export [course]          flashcards for Anki or Quizlet
study-time web <url>...             fetch readable text for research
study-time mcp                      run the MCP server over stdio
"""

from __future__ import annotations

import argparse
import json
import sys
from typing import Any

from .engine import Engine, ToolError


def _print(obj: Any, as_json: bool) -> None:
    if as_json or not isinstance(obj, dict):
        print(json.dumps(obj, indent=2, ensure_ascii=False, default=str))
        return
    for key in ("text", "outline"):
        if key in obj and isinstance(obj[key], str):
            print(obj[key].rstrip())
            rest = {k: v for k, v in obj.items() if k not in (key, "ok")}
            if rest:
                print(json.dumps(rest, indent=2, ensure_ascii=False, default=str), file=sys.stderr)
            return
    print(json.dumps(obj, indent=2, ensure_ascii=False, default=str))


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        prog="study-time", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    p.add_argument("--db", help="database file (default: user data folder, or STUDY_TIME_DB)")
    p.add_argument("--json", action="store_true", help="print raw JSON")
    sub = p.add_subparsers(dest="cmd", required=True)

    s = sub.add_parser("validate", help="check a memory file")
    s.add_argument("memory")
    s = sub.add_parser("index", help="validate, organise and index a memory file")
    s.add_argument("memory")
    s.add_argument("--force", action="store_true")
    s.add_argument("--no-organise", action="store_true")
    s = sub.add_parser("organise", help="rewrite a memory file in canonical form")
    s.add_argument("memory")
    s = sub.add_parser("split", help="split a combined multi-course memory file")
    s.add_argument("memory")
    s.add_argument("out", nargs="?")
    s = sub.add_parser("status", help="course status")
    s.add_argument("course", nargs="?")
    s = sub.add_parser("outline", help="compact course overview")
    s.add_argument("course", nargs="?")
    s = sub.add_parser("get", help="read parts of the memory")
    s.add_argument("course", nargs="?")
    s.add_argument("--scope", nargs="*", default=[])
    s.add_argument("--parts", nargs="*", default=[])
    s.add_argument("--preset")
    s.add_argument("--omit", nargs="*", default=[])
    s.add_argument("--brief", action="store_true")
    s.add_argument("--max-tokens", type=int)
    s.add_argument("--offset", type=int, default=0)
    s = sub.add_parser("search", help="full-text search")
    s.add_argument("query")
    s.add_argument("--course")
    s = sub.add_parser("courses", help="list indexed courses")
    s = sub.add_parser("history", help="past attempts and activity")
    s.add_argument("course", nargs="?")
    s.add_argument("--kind")
    s.add_argument("--limit", type=int, default=20)
    s = sub.add_parser("weak", help="ranked weak points")
    s.add_argument("course", nargs="?")
    s.add_argument("--limit", type=int, default=10)
    s = sub.add_parser("progress", help="mastery per lesson and objective")
    s.add_argument("course", nargs="?")
    s = sub.add_parser("due", help="reviews due today")
    s.add_argument("course", nargs="?")
    s = sub.add_parser("dashboard", help="write the dashboard and progress pages")
    s.add_argument("--out")
    s = sub.add_parser("serve", help="live dashboard on 127.0.0.1")
    s.add_argument("--port", type=int, default=8765)
    s.add_argument("--out")
    s.add_argument("--no-browser", action="store_true")
    s = sub.add_parser("prep", help="extract course files to text")
    s.add_argument("folder")
    s.add_argument("--force", action="store_true")
    s = sub.add_parser("export", help="export flashcards")
    s.add_argument("course", nargs="?")
    s.add_argument("--scope", nargs="*", default=[])
    s.add_argument("--format", choices=["anki", "anki-apkg", "quizlet"], default="anki")
    s.add_argument("--weak-only", action="store_true")
    s.add_argument("--out")
    s = sub.add_parser("web", help="fetch readable text from web pages")
    s.add_argument("urls", nargs="+")
    s.add_argument("--keywords", nargs="*", default=[])
    s.add_argument("--max-tokens", type=int, default=1200)
    s.add_argument("--refresh", action="store_true")
    s.add_argument("--section", type=int)
    sub.add_parser("rules", help="list the memory checker's rules")
    sub.add_parser("config", help="show where the config, database and pages live, and the settings in force")
    sub.add_parser("mcp", help="run the MCP server over stdio")
    return p


def run(args: argparse.Namespace) -> Any:
    if args.cmd == "mcp":
        from .server import main as serve_mcp

        serve_mcp()
        return None
    if args.cmd == "config":
        from . import paths

        return {
            "config_file": str(paths.config_path()),
            "config_file_exists": paths.config_path().exists(),
            "database": str(paths.db_path(args.db)),
            "pages": str(paths.site_dir()),
            "settings": paths.load_config(),
        }
    if args.cmd == "rules":
        from . import _core

        return json.loads(_core.rules())
    # The CLI is not a chat: it never binds to one course.
    e = Engine(db=args.db, session_id="cli", client="cli", config=None)
    e.cfg["one_course_per_chat"] = False
    match args.cmd:
        case "validate":
            return e.memory_validate(memory_path=args.memory)
        case "index":
            return e.memory_index(args.memory, force=args.force, organise=not args.no_organise)
        case "organise":
            return e.memory_organise(args.memory)
        case "split":
            return e.memory_split(args.memory, args.out)
        case "status":
            return e.course_status(args.course)
        case "outline":
            return e.memory_outline(args.course)
        case "get":
            return e.memory_get(
                course_id=args.course,
                scope=args.scope,
                parts=args.parts,
                preset=args.preset,
                omit_fields=args.omit,
                brief=args.brief,
                max_tokens=args.max_tokens,
                offset=args.offset,
                refresh=True,
            )
        case "search":
            return e.memory_search(args.query, course_id=args.course)
        case "courses":
            return e.course_list()
        case "history":
            return e.get_history(args.course, kind=args.kind, limit=args.limit, all_courses=args.course is None)
        case "weak":
            return e.get_weak_points(args.course, limit=args.limit, all_courses=args.course is None)
        case "progress":
            return e.get_progress(args.course)
        case "due":
            return e.due_reviews(args.course, all_courses=args.course is None)
        case "dashboard":
            return e.build_dashboard(args.out)
        case "serve":
            from .dashboard.serve import serve

            serve(e, port=args.port, out=args.out, open_browser=not args.no_browser)
            return None
        case "prep":
            return e.prep_course_folder(args.folder, force=args.force)
        case "export":
            return e.export_flashcards(args.course, args.scope, args.format, args.weak_only, args.out)
        case "web":
            return e.web_gather(args.urls, args.keywords, args.max_tokens, refresh=args.refresh, section=args.section)
    raise SystemExit(f"unknown command {args.cmd}")


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        result = run(args)
    except ToolError as err:
        _print(err.to_dict(), True)
        return 1
    if result is None:
        return 0
    _print(result, args.json)
    if args.cmd == "validate" and isinstance(result, dict) and not result.get("valid", True):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
