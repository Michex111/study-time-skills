"""Flashcard export for Anki (CSV, or .apkg with genanki) and Quizlet (tab-separated).

Cards come from the indexed memory (the Rust core splits the items):
question -> answer, trap -> how to avoid it, easy-to-forget detail -> memory hook,
formula -> the formula with when to use it. Tags: course, lesson, item kind.
"""

from __future__ import annotations

import csv
import hashlib
import io
import json
from datetime import date
from pathlib import Path
from typing import Any

from . import paths


def _clean(s: str) -> str:
    return " ".join((s or "").split())


def make_cards(sources: list[dict[str, Any]], course_id: str) -> list[dict[str, Any]]:
    cards = []
    for s in sources:
        f = s.get("fields", {})
        lesson, kind = s["lesson_id"], s["kind"]
        n = int("".join(ch for ch in lesson if ch.isdigit()) or 0)
        where = f"Lesson {n}"
        if kind == "question":
            answer = f.get("answer")
            if not answer:
                continue
            front, back = s["title"], answer
        elif kind == "tricky":
            front = f"Trap ({where}): {s['title']}"
            back = "\n".join(x for x in (s["body"], f"Avoid: {f['avoid']}" if f.get("avoid") else "") if x)
        elif kind == "forgettable":
            front = f"Easy to forget ({where}): {s['title']}"
            back = "\n".join(x for x in (s["body"], f"Hook: {f['hook']}" if f.get("hook") else "") if x) or s["title"]
        elif kind == "formula":
            parts = s["body"].split(" :: ")
            formula, symbols = parts[0], " :: ".join(parts[1:])
            front = f"Formula ({where}): {s['title']}"
            back = "\n".join(
                x for x in (formula, symbols, f"Use when: {f['use when']}" if f.get("use when") else "") if x
            )
        else:
            continue
        cards.append(
            {
                "front": _clean(front),
                "back": "\n".join(_clean(line) for line in back.split("\n") if line.strip()),
                "tags": [course_id.replace(" ", "_"), lesson, kind],
                "ref": f"{lesson}.{s['item_id']}",
                "objectives": [o.strip() for o in f.get("objectives", "").split(",") if o.strip()],
            }
        )
    return cards


def anki_csv(cards: list[dict[str, Any]]) -> str:
    """CSV with Anki's file headers: comma separated, plain text, tags in column 3."""
    buf = io.StringIO()
    buf.write("#separator:Comma\n#html:false\n#columns:Front,Back,Tags\n#tags column:3\n")
    w = csv.writer(buf, lineterminator="\n")
    for c in cards:
        w.writerow([c["front"], c["back"], " ".join(c["tags"])])
    return buf.getvalue()


def quizlet_tsv(cards: list[dict[str, Any]]) -> str:
    """Quizlet import: term<TAB>definition, one card per line."""

    def one_line(s: str) -> str:
        return s.replace("\t", " ").replace("\r", " ").replace("\n", " / ")

    return "".join(f"{one_line(c['front'])}\t{one_line(c['back'])}\n" for c in cards)


def _stable_id(text: str) -> int:
    return int(hashlib.sha256(text.encode()).hexdigest()[:8], 16) | (1 << 30)


def anki_apkg(cards: list[dict[str, Any]], deck_name: str, out: Path) -> None:
    try:
        import genanki
    except ImportError as e:  # pragma: no cover - optional dependency
        from .engine import ToolError

        raise ToolError(
            "MISSING_DEPENDENCY",
            "the .apkg format needs genanki",
            "Install it with: pip install 'study-time-tools[anki]', or export format 'anki' (CSV).",
        ) from e
    model = genanki.Model(
        _stable_id("study-time-basic"),
        "Study Time Basic",
        fields=[{"name": "Front"}, {"name": "Back"}],
        templates=[
            {
                "name": "Card 1",
                "qfmt": "{{Front}}",
                "afmt": '{{FrontSide}}<hr id="answer">{{Back}}',
            }
        ],
    )
    deck = genanki.Deck(_stable_id(deck_name), deck_name)
    for c in cards:
        from html import escape

        note = genanki.Note(
            model=model,
            fields=[escape(c["front"]), escape(c["back"]).replace("\n", "<br>")],
            tags=c["tags"],
            guid=genanki.guid_for(deck_name, c["ref"], c["front"]),
        )
        deck.add_note(note)
    genanki.Package(deck).write_to_file(str(out))


def export(engine, course_id: str, scope: list[str], fmt: str, weak_only: bool, out: Path | None) -> dict[str, Any]:
    from .engine import ToolError, _j

    sources = _j(engine.core.card_sources, course_id, scope)
    cards = make_cards(sources, course_id)
    if weak_only:
        weak = _j(engine.core.weak_points, course_id, scope, 50, config_json=engine.analytics)
        targets = {w["target_ref"] for w in weak}
        keep = []
        for c in cards:
            lesson = c["ref"].split(".")[0]
            objs = {o if "." in o else f"{lesson}.{o}" for o in c["objectives"]}
            if c["ref"] in targets or objs & targets:
                keep.append(c)
        cards = keep
    if not cards:
        raise ToolError(
            "NO_CARDS",
            "no flashcards for this scope" + (" and these weak points" if weak_only else ""),
            "Plan the lessons first, or drop weak_only.",
        )
    title = next((c["title"] for c in json.loads(engine.core.course_list()) if c["course_id"] == course_id), course_id)
    folder = out or (paths.data_dir() / "exports")
    folder.mkdir(parents=True, exist_ok=True)
    stem = f"{course_id}{'-weak' if weak_only else ''}-{date.today().isoformat()}"
    if fmt == "anki":
        path = folder / f"{stem}.anki.csv"
        path.write_text(anki_csv(cards), encoding="utf-8")
        how = "Anki: File > Import, pick this file. Fields map to Front and Back; tags come from column 3."
    elif fmt == "anki-apkg":
        path = folder / f"{stem}.apkg"
        anki_apkg(cards, f"Study Time::{title}", path)
        how = "Anki: File > Import, pick this .apkg file."
    elif fmt == "quizlet":
        path = folder / f"{stem}.quizlet.tsv"
        path.write_text(quizlet_tsv(cards), encoding="utf-8")
        how = "Quizlet: Create > Import, paste the file's text; between term and definition: Tab, between cards: New line."
    else:
        raise ToolError("INVALID_INPUT", f"unknown format {fmt}", "Use anki, anki-apkg or quizlet.")
    kinds: dict[str, int] = {}
    for c in cards:
        kinds[c["tags"][2]] = kinds.get(c["tags"][2], 0) + 1
    return {"path": str(path), "format": fmt, "cards": len(cards), "by_kind": kinds, "how_to_import": how}
