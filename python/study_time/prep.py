"""Course folder prep: turn PDFs, slides and documents into clean, ordered text.

Writes `<folder>/.study-time/prep/NN_<name>.txt` and `manifest.json`. Each entry gives
the type guess, the lecture number, the page or slide count, a token estimate and
whether extraction worked. Text carries `[page N]` or `[slide N]` markers so the
planner can cite `R01 slide 5` without opening the original again.

Prep is incremental: a file whose content hash is unchanged is not extracted again.
Original files are never modified. Scanned PDFs with no text layer are marked FAILED
(there is no OCR in this version).
"""

from __future__ import annotations

import json
import re
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from . import _core

SUPPORTED = {".pdf", ".pptx", ".docx", ".txt", ".md"}
SKIP_DIRS = {".study-time", ".git", "__pycache__", "node_modules"}
MIN_CHARS_PER_PAGE = 25

TYPE_RULES: list[tuple[str, str]] = [
    ("SOLUTIONS", r"\b(solutions?|answer key|answers|memo(randum)?|mark(ing)? scheme|worked answers)\b"),
    ("PAST-PAPER", r"\b(past[\s_-]*papers?|final[\s_-]*exam|mid[\s_-]*term|examination|exam\b|paper \d)"),
    ("ASSIGNMENT", r"\b(assignment|homework|hw[\s_-]*\d|problem[\s_-]*set|pset|coursework|project brief)"),
    ("PRACTICE", r"\b(practice|exercises?|worksheet|tutorial|tut[\s_-]*\d|quiz|review questions|drill)"),
    ("SYLLABUS", r"\b(syllabus|course outline|module (guide|outline)|course guide|handbook|schedule)\b"),
    ("TEXTBOOK", r"\b(textbook|chapter \d+ of|edition)\b"),
    (
        "LECTURE-NOTE",
        r"\b(lecture|lec[\s_-]*\d|notes?|week[\s_-]*\d|wk[\s_-]*\d|chapter|unit|topic|module|session|class)\b",
    ),
]
TYPE_ORDER = [
    "SYLLABUS",
    "LECTURE-NOTE",
    "SLIDES",
    "TEXTBOOK",
    "PRACTICE",
    "ASSIGNMENT",
    "PAST-PAPER",
    "SOLUTIONS",
    "OTHER",
]
NUMBER_RE = re.compile(
    r"(?:lecture|lect|lec|week|wk|chapter|chap|ch|unit|topic|module|mod|session|class|lesson|l)[\s_\-.#]*0*(\d{1,3})\b",
    re.I,
)
SEQ_RE = re.compile(
    r"(?:assignment|homework|hw|problem[\s_-]*set|pset|tutorial|tut|quiz|practice|worksheet)[\s_\-.#]*0*(\d{1,3})\b",
    re.I,
)


def _norm(s: str) -> str:
    return re.sub(r"[_\-.]+", " ", s.lower())


def guess_type(name: str, first_text: str, ext: str) -> str:
    stem = _norm(Path(name).stem)
    for kind, pat in TYPE_RULES:
        if re.search(pat, stem, re.I):
            if kind == "LECTURE-NOTE" and ext == ".pptx":
                return "SLIDES"
            return kind
    head = _norm(first_text[:600])
    for kind, pat in TYPE_RULES:
        if re.search(pat, head, re.I):
            return "SLIDES" if kind == "LECTURE-NOTE" and ext == ".pptx" else kind
    return "SLIDES" if ext == ".pptx" else "OTHER"


def guess_numbers(name: str, first_text: str) -> tuple[int | None, int | None]:
    """(lecture number, sequence number of an assignment or practice set)."""
    stem = Path(name).stem
    lec = NUMBER_RE.search(_norm(stem)) or NUMBER_RE.search(_norm(first_text[:400]))
    seq = SEQ_RE.search(_norm(stem)) or SEQ_RE.search(_norm(first_text[:400]))
    lecture = int(lec.group(1)) if lec else None
    if lecture is None:
        bare = re.match(r"^\s*0*(\d{1,2})\b", stem)
        lecture = int(bare.group(1)) if bare else None
    return lecture, int(seq.group(1)) if seq else None


def _clean_lines(text: str) -> str:
    text = text.replace("\r\n", "\n").replace("\r", "\n").replace(" ", " ")
    text = re.sub(r"(\w)-\n(\w)", r"\1\2", text)  # words split across lines
    text = re.sub(r"[ \t]+", " ", text)
    text = re.sub(r"\n{3,}", "\n\n", text)
    return "\n".join(line.rstrip() for line in text.split("\n")).strip()


def _drop_running_heads(pages: list[str]) -> list[str]:
    """Remove header and footer lines repeated on most pages (course name, page numbers)."""
    if len(pages) < 4:
        return pages
    counts: Counter[str] = Counter()
    for p in pages:
        lines = [ln.strip() for ln in p.split("\n") if ln.strip()]
        for ln in set(lines[:2] + lines[-2:]):
            counts[re.sub(r"\d+", "#", ln)] += 1
    common = {k for k, v in counts.items() if v >= 0.6 * len(pages) and len(k) < 80}
    out = []
    for p in pages:
        out.append("\n".join(ln for ln in p.split("\n") if re.sub(r"\d+", "#", ln.strip()) not in common))
    return out


def extract_pdf(path: Path) -> tuple[str, int, str | None]:
    from pypdf import PdfReader

    reader = PdfReader(str(path))
    if reader.is_encrypted:
        try:
            reader.decrypt("")
        except Exception:  # noqa: BLE001
            return "", len(reader.pages), "The PDF is password-protected. Save an unlocked copy and run prep again."
    pages = []
    for p in reader.pages:
        try:
            pages.append(_clean_lines(p.extract_text() or ""))
        except Exception:  # noqa: BLE001 - one broken page should not stop the rest
            pages.append("")
    n = len(pages)
    if n and sum(len(p) for p in pages) / n < MIN_CHARS_PER_PAGE:
        return (
            "",
            n,
            "This looks like a scanned PDF with no text layer. OCR it (for example with your PDF app) or upload the original slides, then run prep again.",
        )
    pages = _drop_running_heads(pages)
    return "\n\n".join(f"[page {i}]\n{t}" for i, t in enumerate(pages, 1) if t.strip()), n, None


def extract_pptx(path: Path) -> tuple[str, int, str | None]:
    from pptx import Presentation

    prs = Presentation(str(path))
    out = []
    for i, slide in enumerate(prs.slides, 1):
        lines: list[str] = []
        title = (
            slide.shapes.title.text.strip()
            if slide.shapes.title is not None and slide.shapes.title.has_text_frame
            else ""
        )
        if title:
            lines.append(f"# {title}")
        for shape in slide.shapes:
            if shape == slide.shapes.title:
                continue
            if shape.has_text_frame:
                for para in shape.text_frame.paragraphs:
                    t = "".join(r.text for r in para.runs).strip()
                    if t:
                        lines.append(("  " * para.level) + "- " + t)
            if getattr(shape, "has_table", False) and shape.has_table:
                for row in shape.table.rows:
                    lines.append(" | ".join(c.text.strip() for c in row.cells))
        if slide.has_notes_slide:
            notes = slide.notes_slide.notes_text_frame.text.strip()
            if notes:
                lines.append(f"notes: {notes}")
        out.append(f"[slide {i}]\n" + "\n".join(lines))
    n = len(prs.slides)
    text = _clean_lines("\n\n".join(out))
    if n and len(re.sub(r"\[slide \d+\]", "", text).strip()) < MIN_CHARS_PER_PAGE:
        return "", n, "The slides hold no text (images only?). Export them with text, or add the lecture notes."
    return text, n, None


def extract_docx(path: Path) -> tuple[str, int, str | None]:
    import docx

    d = docx.Document(str(path))
    lines = []
    for block in d.element.body.iterchildren():
        tag = block.tag.rsplit("}", 1)[-1]
        if tag == "p":
            para = docx.text.paragraph.Paragraph(block, d)
            t = para.text.strip()
            if not t:
                continue
            style = (para.style.name or "").lower() if para.style is not None else ""
            m = re.match(r"heading (\d)", style)
            if m:
                lines.append("#" * int(m.group(1)) + " " + t)
            elif "list" in style:
                lines.append("- " + t)
            else:
                lines.append(t)
        elif tag == "tbl":
            table = docx.table.Table(block, d)
            for row in table.rows:
                lines.append(" | ".join(c.text.strip() for c in row.cells))
    text = _clean_lines("\n".join(lines))
    return text, max(1, len(text) // 3000), None if text else "The document is empty."


def extract_text_file(path: Path) -> tuple[str, int, str | None]:
    raw = path.read_bytes()
    for enc in ("utf-8-sig", "utf-16", "cp1252", "latin-1"):
        try:
            text = raw.decode(enc)
            break
        except UnicodeDecodeError:
            continue
    text = _clean_lines(text)
    return text, max(1, len(text) // 3000), None if text else "The file is empty."


EXTRACTORS = {
    ".pdf": extract_pdf,
    ".pptx": extract_pptx,
    ".docx": extract_docx,
    ".txt": extract_text_file,
    ".md": extract_text_file,
}


def _safe_name(stem: str) -> str:
    s = re.sub(r"[^\w\- ]+", "", stem).strip().replace(" ", "_")
    return s[:60] or "file"


def _files(folder: Path) -> list[Path]:
    out = []
    for p in sorted(folder.rglob("*")):
        rel = p.relative_to(folder)
        if any(part in SKIP_DIRS or part.startswith(".") for part in rel.parts[:-1]):
            continue
        if p.is_file() and p.suffix.lower() in SUPPORTED and not p.name.startswith(("~$", ".")):
            if p.name.lower().startswith("study-time-memory"):
                continue
            out.append(p)
    return out


def prep_folder(folder: Path, force: bool = False) -> dict[str, Any]:
    from .engine import ToolError

    folder = folder.expanduser()
    if not folder.is_dir():
        raise ToolError("FILE_NOT_FOUND", f"{folder} is not a folder", "Pass the folder that holds the course files.")
    prep_dir = folder / ".study-time" / "prep"
    prep_dir.mkdir(parents=True, exist_ok=True)
    manifest_path = prep_dir / "manifest.json"
    try:
        previous = {e["file"]: e for e in json.loads(manifest_path.read_text(encoding="utf-8")).get("files", [])}
    except (OSError, ValueError):
        previous = {}

    entries = []
    for path in _files(folder):
        rel = path.relative_to(folder).as_posix()
        digest = _core.sha256(path.read_bytes())
        old = previous.get(rel)
        if (
            old
            and not force
            and old.get("sha256") == digest
            and (old.get("read") == "FAILED" or (prep_dir / old.get("out", "")).is_file())
        ):
            entry = dict(old)
            entry["reused"] = True
            entry["_content"] = (prep_dir / old["out"]).read_text(encoding="utf-8") if old.get("read") == "FULL" else ""
            entries.append(entry)
            continue
        ext = path.suffix.lower()
        try:
            text, count, hint = EXTRACTORS[ext](path)
        except Exception as e:  # noqa: BLE001
            text, count, hint = "", 0, f"Could not read the file ({type(e).__name__}: {e}). Is it damaged or locked?"
        first = text[:1500]
        kind = guess_type(path.name, first, ext)
        lecture, seq = guess_numbers(path.name, first)
        header = f"# {rel} | type: {kind} | lecture: {lecture or 'not stated'} | {count} {'slide' if ext == '.pptx' else 'page'}s\n\n"
        entries.append(
            {
                "file": rel,
                "sha256": digest,
                "type": kind,
                "lecture": lecture,
                "number": seq,
                "unit": "slide" if ext == ".pptx" else "page",
                "count": count,
                "chars": len(text),
                "tokens_est": _core.estimate_tokens(text),
                "read": "FAILED" if hint and not text else "FULL",
                "hint": hint,
                "reused": False,
                "_content": header + text + "\n" if text else "",
            }
        )

    def order(e: dict[str, Any]) -> tuple:
        lec = e["lecture"] if e["lecture"] is not None else 999
        return (
            TYPE_ORDER.index(e["type"]) if e["type"] in ("SYLLABUS",) else 1,
            lec,
            TYPE_ORDER.index(e["type"]),
            e["number"] or 0,
            e["file"].lower(),
        )

    entries.sort(key=order)
    wanted = set()
    for i, e in enumerate(entries, 1):
        e["n"] = i
        out_name = f"{i:02d}_{_safe_name(Path(e['file']).stem)}.txt"
        e["out"] = out_name
        wanted.add(out_name)
        content = e.pop("_content")
        if e["read"] == "FULL" and content:
            (prep_dir / out_name).write_text(content, encoding="utf-8")
    for stale in prep_dir.glob("*.txt"):
        if stale.name not in wanted:
            stale.unlink()

    manifest = {
        "folder": str(folder),
        "generated_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "notes_types": ["LECTURE-NOTE", "SLIDES", "TEXTBOOK", "SYLLABUS"],
        "question_types": ["ASSIGNMENT", "PRACTICE", "PAST-PAPER", "SOLUTIONS"],
        "files": entries,
    }
    manifest_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    failed = [e for e in entries if e["read"] == "FAILED"]
    lines = [
        f"{e['n']:02d} {e['out']} | {e['type']} | lecture {e['lecture'] or '-'} | {e['count']} {e['unit']}s | ~{e['tokens_est']} tokens | {e['read']}"
        + (" (reused)" if e.get("reused") else "")
        for e in entries
    ]
    return {
        "prep_dir": str(prep_dir),
        "manifest": str(manifest_path),
        "files": lines,
        "failed": [f"{e['file']}: {e['hint']}" for e in failed],
        "total_tokens_est": sum(e["tokens_est"] for e in entries),
        "reused": sum(1 for e in entries if e.get("reused")),
    }
