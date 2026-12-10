"""Phase 6: course folder prep, flashcard export and website context gathering."""

from __future__ import annotations

import csv
import io
import json
import shutil
import sys
import threading
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parent))
import scenario  # noqa: E402
from study_time.engine import Engine, ToolError  # noqa: E402
from study_time.flashcards import anki_csv, make_cards, quizlet_tsv  # noqa: E402
from study_time.prep import guess_numbers, guess_type, prep_folder  # noqa: E402
from study_time.web import classify, focus, html_to_markdown, split_sections  # noqa: E402


def make_pdf(path: Path, pages: list[str]) -> None:
    """A minimal valid PDF with one line of Helvetica text per page (empty string: a page with no text)."""
    objs: list[bytes] = []
    kids = " ".join(f"{3 + 2 * i} 0 R" for i in range(len(pages)))
    objs.append(b"<< /Type /Catalog /Pages 2 0 R >>")
    objs.append(f"<< /Type /Pages /Kids [{kids}] /Count {len(pages)} >>".encode())
    font_id = 3 + 2 * len(pages)
    for i, text in enumerate(pages):
        content_id = 4 + 2 * i
        objs.append(
            f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents {content_id} 0 R "
            f"/Resources << /Font << /F1 {font_id} 0 R >> >> >>".encode()
        )
        lines = [ln.replace("(", "[").replace(")", "]") for ln in text.split("\n")] if text else []
        ops = "BT /F1 12 Tf 72 720 Td 14 TL " + " ".join(f"({ln}) Tj T*" for ln in lines) + " ET" if lines else ""
        stream = ops.encode()
        objs.append(b"<< /Length %d >>\nstream\n" % len(stream) + stream + b"\nendstream")
    objs.append(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>")
    out = io.BytesIO()
    out.write(b"%PDF-1.4\n")
    offsets = []
    for n, body in enumerate(objs, 1):
        offsets.append(out.tell())
        out.write(f"{n} 0 obj\n".encode() + body + b"\nendobj\n")
    xref = out.tell()
    out.write(f"xref\n0 {len(objs) + 1}\n0000000000 65535 f \n".encode())
    for off in offsets:
        out.write(f"{off:010d} 00000 n \n".encode())
    out.write(f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode())
    path.write_bytes(out.getvalue())


@pytest.fixture()
def course_folder(tmp_path):
    folder = tmp_path / "Documents" / "Claude" / "Study Time" / "Probability"
    folder.mkdir(parents=True)
    make_pdf(
        folder / "Lecture 2 - Conditional probability.pdf",
        ["Lecture 2: Conditional probability\nP(A|B) = P(A and B) / P(B)", "Bayes rule\nCourse STAT 1010"],
    )
    make_pdf(
        folder / "Lecture1_Counting.pdf",
        ["Week 1 Counting\nPermutations and combinations", "Combinations C(n,k)\nCourse STAT 1010"],
    )
    make_pdf(folder / "scanned-past-paper-2024.pdf", ["", "", ""])
    make_pdf(folder / "Assignment 2.pdf", ["Assignment 2\nQ1 Find P(A|B)"])
    from pptx import Presentation
    from pptx.util import Inches

    prs = Presentation()
    for title, bullet in [
        ("Random variables", "A function from outcomes to numbers"),
        ("Expected value", "E[X] = sum x p(x)"),
    ]:
        s = prs.slides.add_slide(prs.slide_layouts[1])
        s.shapes.title.text = title
        s.placeholders[1].text_frame.text = bullet
        s.notes_slide.notes_text_frame.text = "Stress: weights must add to 1"
    tb = prs.slides[0].shapes.add_textbox(Inches(1), Inches(5), Inches(4), Inches(1))
    tb.text_frame.text = "Lecture 3"
    prs.save(str(folder / "Week 3 slides.pptx"))
    import docx

    d = docx.Document()
    d.add_heading("STAT 1010 Course outline", 1)
    d.add_paragraph("Learning outcomes for the course.")
    d.add_paragraph("Compute conditional probabilities", style="List Bullet")
    d.save(str(folder / "Syllabus.docx"))
    (folder / "notes.txt").write_text("Lecture 4 notes: variance\nVar(X) = E[X^2] - E[X]^2\n", encoding="utf-8")
    return folder


def test_prep_orders_and_labels_files(course_folder):
    before = {p.name: p.read_bytes() for p in course_folder.iterdir() if p.is_file()}
    out = prep_folder(course_folder)
    manifest = json.loads(Path(out["manifest"]).read_text(encoding="utf-8"))
    files = {e["file"]: e for e in manifest["files"]}
    order = [e["file"] for e in manifest["files"]]
    assert order[0] == "Syllabus.docx"
    assert (
        order.index("Lecture1_Counting.pdf")
        < order.index("Lecture 2 - Conditional probability.pdf")
        < order.index("Week 3 slides.pptx")
        < order.index("notes.txt")
    )
    assert files["Lecture1_Counting.pdf"]["type"] == "LECTURE-NOTE" and files["Lecture1_Counting.pdf"]["lecture"] == 1
    assert files["Week 3 slides.pptx"]["type"] == "SLIDES" and files["Week 3 slides.pptx"]["count"] == 2
    assert files["Assignment 2.pdf"]["type"] == "ASSIGNMENT" and files["Assignment 2.pdf"]["number"] == 2
    assert files["Syllabus.docx"]["type"] == "SYLLABUS"
    scanned = files["scanned-past-paper-2024.pdf"]
    assert scanned["read"] == "FAILED" and "scanned" in scanned["hint"] and scanned["type"] == "PAST-PAPER"
    assert any("scanned" in f for f in out["failed"])
    text = (Path(out["prep_dir"]) / files["Lecture 2 - Conditional probability.pdf"]["out"]).read_text(encoding="utf-8")
    assert "[page 1]" in text and "[page 2]" in text and "Bayes rule" in text
    slides = (Path(out["prep_dir"]) / files["Week 3 slides.pptx"]["out"]).read_text(encoding="utf-8")
    assert "[slide 2]" in slides and "# Expected value" in slides and "notes: Stress" in slides
    assert files["Lecture1_Counting.pdf"]["out"].startswith(f"{files['Lecture1_Counting.pdf']['n']:02d}_")
    # Originals untouched; second run reuses everything.
    assert before == {p.name: p.read_bytes() for p in course_folder.iterdir() if p.is_file()}
    again = prep_folder(course_folder)
    assert again["reused"] == len(manifest["files"])
    assert sorted(p.name for p in Path(out["prep_dir"]).glob("*.txt")) == sorted(
        e["out"] for e in manifest["files"] if e["read"] == "FULL"
    )


def test_type_and_number_guesses():
    assert guess_type("Assignment 3 Solutions.pdf", "", ".pdf") == "SOLUTIONS"
    assert guess_type("MECH2100_Final_Exam_2023.pdf", "", ".pdf") == "PAST-PAPER"
    assert guess_type("random.pdf", "Tutorial sheet 4: entropy", ".pdf") == "PRACTICE"
    assert guess_numbers("Lec05_FirstLaw.pdf", "") == (5, None)
    assert guess_numbers("HW3.pdf", "") == (None, 3)
    assert guess_numbers("handout.pdf", "Week 7: Cycles") == (7, None)


def test_flashcards_anki_and_quizlet(tmp_path):
    core, db = scenario.build(tmp_path)
    e = Engine(db=str(db), session_id="t", config={"one_course_per_chat": True, "keep_backups": 5, "analytics": {}})
    sources = json.loads(core.card_sources("stat-1010", []))
    cards = make_cards(sources, "stat-1010")
    kinds = {c["tags"][2] for c in cards}
    assert kinds == {"question", "tricky", "forgettable", "formula"}
    trap = next(c for c in cards if c["ref"] == "L02.T1")
    assert trap["front"].startswith("Trap (Lesson 2)") and "Avoid: write the event after the bar" in trap["back"]
    formula = next(c for c in cards if c["ref"] == "L01.F1")
    assert "C(n, k) = n! / (k! (n - k)!)" in formula["back"] and "Use when:" in formula["back"]

    out = e.export_flashcards("stat-1010", [], "anki", False, str(tmp_path / "exp"))
    text = Path(out["path"]).read_text(encoding="utf-8")
    # Parse the way Anki's importer does: '#key:value' header lines, then CSV rows of the declared columns.
    header = [ln for ln in text.splitlines() if ln.startswith("#")]
    assert header == ["#separator:Comma", "#html:false", "#columns:Front,Back,Tags", "#tags column:3"]
    rows = list(csv.reader(io.StringIO("\n".join(ln for ln in text.split("\n") if not ln.startswith("#")))))
    rows = [r for r in rows if r]
    assert len(rows) == out["cards"] == len(cards)
    assert all(len(r) == 3 and r[0] and r[1] and "stat-1010" in r[2].split() for r in rows)

    q = quizlet_tsv(cards)
    assert all(line.count("\t") == 1 for line in q.splitlines())
    weak = e.export_flashcards("stat-1010", [], "quizlet", True, str(tmp_path / "exp"))
    assert 0 < weak["cards"] < len(cards)
    apkg = e.export_flashcards("stat-1010", ["L1"], "anki-apkg", False, str(tmp_path / "exp"))
    assert Path(apkg["path"]).stat().st_size > 1000
    assert anki_csv([]).startswith("#separator:Comma")
    hist = e.get_history("stat-1010", kind="flashcards_export")["history"]
    assert len(hist) == 3


ARTICLE = (
    """<!DOCTYPE html><html class="menu-open"><head><title>Bayes rule explained | Example University</title>
<meta name="author" content="Dr Example"><meta property="article:published_time" content="2025-03-01">
<script>var tracking = 1;</script><style>.x{}</style></head><body>
<nav><a href="/">Home</a> <a href="/courses">Courses</a></nav>
<div class="cookie-banner">We use cookies</div>
<main><h1>Bayes rule explained</h1><p>Bayes rule reverses a conditional probability.</p>
<input type="hidden" name="csrf" hidden>
<h2>The formula</h2><p>The rule is <math alttext="P(A|B)=\\frac{P(B|A)P(A)}{P(B)}"><mi>P</mi></math> for events A and B.</p>
<h2>Base rate neglect</h2><p>Students often ignore the base rate in the denominator. Work with counts out of 1000.</p>
<ul><li>Write the prior first</li><li>Add every way the evidence can happen</li></ul>
<h2>History</h2><p>"""
    + ("Thomas Bayes lived in the eighteenth century. " * 120)
    + """</p>
<pre><code>posterior = prior * likelihood / evidence</code></pre>
</main><footer>Copyright Example University</footer><aside class="related">Related posts</aside></body></html>"""
)


@pytest.fixture()
def site_server(tmp_path):
    root = tmp_path / "www"
    root.mkdir()
    (root / "bayes.html").write_text(ARTICLE, encoding="utf-8")
    (root / "private").mkdir()
    (root / "private" / "page.html").write_text("<p>secret</p>", encoding="utf-8")
    (root / "robots.txt").write_text("User-agent: *\nDisallow: /private/\n", encoding="utf-8")
    hits = []

    class H(SimpleHTTPRequestHandler):
        def __init__(self, *a, **k):
            super().__init__(*a, directory=str(root), **k)

        def log_message(self, *a):
            hits.append(self.path)

    httpd = ThreadingHTTPServer(("127.0.0.1", 0), H)
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    yield f"http://127.0.0.1:{httpd.server_address[1]}", hits
    httpd.shutdown()


def test_extraction_keeps_content_drops_chrome():
    md, title, meta = html_to_markdown(ARTICLE)
    assert title == "Bayes rule explained | Example University"
    assert "Home" not in md and "cookies" not in md and "Copyright" not in md and "Related posts" not in md
    assert "var tracking" not in md
    assert "## Base rate neglect" in md and "- Write the prior first" in md
    assert "$P(A|B)=\\frac{P(B|A)P(A)}{P(B)}$" in md
    assert "posterior = prior * likelihood / evidence" in md
    assert meta["author"] == "Dr Example"
    sections = split_sections(md)
    chosen, truncated = focus(sections, ["base rate", "denominator"], 150)
    joined = " ".join(s["text"] for s in chosen)
    assert "base rate" in joined and "eighteenth century" not in joined and truncated


def test_web_gather_policy_cache_and_robots(tmp_path, site_server):
    base, hits = site_server
    e = Engine(
        db=str(tmp_path / "db.sqlite"),
        session_id="w",
        config={"web": {"timeout_seconds": 5, "respect_robots": True, "max_age_days": 30, "user_agent": "test"}},
    )
    r = e.web_gather([f"{base}/bayes.html"], ["base rate"], max_tokens_per_page=300)
    p = r["pages"][0]
    assert p["ok"] and p["cache"].startswith("miss") and p["list"] == "UNLISTED"
    assert "vetting check" in p["policy_note"]
    assert p["author"] == "Dr Example" and p["published"] == "2025-03-01"
    assert p["reference"].startswith("Bayes rule explained | Example University | url: ")
    assert "list: VETTED" in p["reference"] and "opened: YES" in p["reference"]
    assert p["tokens_returned"] <= 330 < p["tokens_total"]
    assert any("*" in s for s in p["sections"])
    n_hits = len([h for h in hits if "bayes" in h])
    again = e.web_gather([f"{base}/bayes.html"], ["history"], max_tokens_per_page=300)
    assert again["pages"][0]["cache"].startswith("hit")
    assert len([h for h in hits if "bayes" in h]) == n_hits  # served from the cache
    sec = e.web_gather([f"{base}/bayes.html"], section=1)["pages"][0]
    assert sec["text"].startswith("[section 1]")
    blocked = e.web_gather(["https://www.chegg.com/homework-help/x"])["pages"][0]
    assert not blocked["ok"] and blocked["list"] == "BLOCKED"
    robots = e.web_gather([f"{base}/private/page.html"])["pages"][0]
    assert not robots["ok"] and "robots.txt" in robots["error"]
    missing = e.web_gather([f"{base}/nope.html"])["pages"][0]
    assert not missing["ok"] and "404" in missing["error"]
    with pytest.raises(ToolError):
        e.web_gather([])


def test_classify_against_approved_sources():
    assert classify("https://ocw.mit.edu/courses/x")["list"] == "APPROVED"
    assert classify("https://openstax.org/books/x")["grade"] == "A"
    assert classify("https://www.coursehero.com/file/1")["list"] == "BLOCKED"
    assert classify("https://maths.ox.ac.uk/notes")["list"] == "APPROVED"
    assert classify("https://someblog.io/post")["list"] == "UNLISTED"


def test_prep_tool_shape(course_folder):
    e = Engine(db=":memory:", session_id="p", config={"keep_backups": 5})
    out = e.prep_course_folder(str(course_folder))
    assert out["ok"] and out["files"][0].startswith("01 01_Syllabus.txt | SYLLABUS")
    shutil.rmtree(course_folder / ".study-time")
