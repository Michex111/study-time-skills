"""Phase 5: dashboard and progress pages for the scenario data.

* snapshot of the values every section shows (tests/snapshots/dashboard.json;
  refresh with UPDATE_SNAPSHOTS=1 after an intended change);
* the pages load with no network requests and no script errors (Playwright);
* heatmap, cards, feed, trend, weak points and the lesson table show the expected values;
* they fit a 375 px screen and work in dark mode.
"""

from __future__ import annotations

import html as htmlmod
import json
import os
import re
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parent))
import scenario  # noqa: E402
from study_time.dashboard.render import build_site, describe, lesson_words, render_pages  # noqa: E402

SNAP = Path(__file__).parent / "snapshots" / "dashboard.json"


@pytest.fixture(scope="module")
def site(tmp_path_factory):
    tmp = tmp_path_factory.mktemp("dash")
    core, _ = scenario.build(tmp)
    data = scenario.dashboard_data(core)
    out = tmp / "site with spaces"
    build_site(data, out)
    return data, out


def _text(html: str) -> str:
    return htmlmod.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", html)).strip())


def _section(html: str, test_id: str) -> str:
    """Text of the first element carrying data-test=<id> (its tag must not nest inside itself)."""
    m = re.search(rf'<(\w+)[^>]*data-test="{re.escape(test_id)}"[^>]*>(.*?)</\1>', html, re.S)
    return _text(m.group(2)) if m else ""


def _cards(html: str) -> list[str]:
    return [_text(x) for x in re.findall(r'<a class="card course-card".*?</a>', html, re.S)]


def test_feed_wording():
    assert lesson_words(["L01", "L02", "L03"]) == "lessons 1 to 3"
    assert lesson_words("L05") == "Lesson 5"
    a = {"kind": "quiz", "scope": ["L05"], "attempt": {"score": 7.0, "max_score": 10.0, "percent": 70.0}}
    assert describe(a) == "Took quiz on Lesson 5: 7/10 (70%)"
    assert (
        describe({"kind": "course_summary", "scope": ["L01", "L02", "L03"]})
        == "Requested course summary: lessons 1 to 3"
    )
    assert describe({"kind": "plan_lesson", "scope": ["L06"]}) == "Planned Lesson 6"


def test_snapshot_of_section_values(site):
    data, out = site
    pages = render_pages(data)
    index, course = pages["index.html"], pages["course/stat-1010.html"]
    snap = {
        "totals": {k: _section(index, k) for k in ("streak-current", "quizzes", "tests", "questions", "average")},
        "cards": _cards(index),
        "feed": [_text(x) for x in re.findall(r'<span class="feed-text">(.*?)</span>', index)],
        "weak": _section(index, "weak"),
        "due": _section(index, "due"),
        "lessons": _section(course, "lessons"),
        "gaps": _section(course, "gaps"),
        "resources": _section(course, "resources"),
    }
    if os.environ.get("UPDATE_SNAPSHOTS") or not SNAP.exists():
        SNAP.write_text(json.dumps(snap, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    assert snap == json.loads(SNAP.read_text(encoding="utf-8"))
    # Values checked by hand against core/tests/scenario.rs.
    assert snap["totals"] == {"streak-current": "3", "quizzes": "5", "tests": "1", "questions": "18", "average": "68%"}
    assert snap["feed"][0] == "Requested lesson summary: Lesson 2"
    assert "Took quiz on Lesson 1: 2/2 (100%)" in snap["feed"]
    assert "Took practice test on lessons 1 to 2: 6/8 (75%)" in snap["feed"]
    assert "Planned Lesson 2" in snap["feed"]
    assert snap["weak"].startswith("Weak point Lesson Mastery Answers Trend Next step objective Apply Bayes' rule")
    assert "Lesson 1 Counting and sample spaces ✓ Planned ✓ Balanced note: sufficient Med" in snap["lessons"]
    assert "Lesson 3 Random variables ○ Not planned" in snap["lessons"]
    assert "No practice on tree diagrams" in snap["gaps"]


def test_pages_are_self_contained(site):
    _, out = site
    for p in [out / "index.html", *(out / "course").glob("*.html")]:
        html = p.read_text(encoding="utf-8")
        assert not re.search(r'(src|href)="(https?:)?//', html), p
        assert "<link" not in html and "@import" not in html


pw = pytest.importorskip("playwright.sync_api")


@pytest.fixture(scope="module")
def browser():
    with pw.sync_playwright() as p:
        try:
            b = p.chromium.launch()
        except Exception as e:  # noqa: BLE001
            # A preinstalled Chromium of another version (set PLAYWRIGHT_CHROMIUM to override).
            exe = os.environ.get("PLAYWRIGHT_CHROMIUM", "/opt/pw-browsers/chromium")
            if not Path(exe).exists():
                pytest.skip(f"no browser: {e}")
            b = p.chromium.launch(executable_path=exe)
        yield b
        b.close()


def _open(browser, url, width=1100, scheme="light"):
    page = browser.new_page(viewport={"width": width, "height": 900}, color_scheme=scheme)
    problems: list[str] = []
    page.on("request", lambda r: None if r.url.startswith(("file:", "data:")) else problems.append("net " + r.url))
    page.on("pageerror", lambda e: problems.append("js " + str(e)))
    page.goto(url)
    page.wait_for_timeout(200)
    return page, problems


def test_dashboard_in_browser(site, browser):
    _, out = site
    page, problems = _open(browser, (out / "index.html").as_uri())
    assert problems == []
    cells = page.locator("#heatmap rect")
    assert cells.count() >= 365
    nov30 = page.locator('#heatmap rect[data-date="2026-11-30"]')
    assert nov30.get_attribute("data-count") == "2" and nov30.get_attribute("data-level") == "4"
    nov30.hover()
    assert "2 activities" in page.locator(".tooltip").inner_text()
    assert "1 quiz" in page.locator(".tooltip").inner_text()
    assert page.locator("#trend circle").count() == 6
    assert page.locator(".course-card").first.locator('[data-test="mastery"]').inner_text() == "78%"
    # Filters: one course hides the other course's card and feed items.
    page.select_option("#f-course", "math-1200")
    assert page.locator('.panel[data-panel="overview"] .course-card:visible').count() == 1
    assert page.locator("#trend circle").count() == 1
    page.click('[data-tab="history"]')
    visible = page.locator("#feed li:visible").all_inner_texts()
    assert visible and all("Linear Algebra" in t for t in visible)
    # Sortable table.
    page.select_option("#f-course", "")
    page.click('[data-tab="weak"]')
    page.click('[data-test="weak"] th:nth-child(3)')
    first = page.locator('[data-test="weak"] tbody tr').first.inner_text()
    assert "40%" in first


def test_theme_toggle_and_dark_mode(site, browser):
    _, out = site
    page, problems = _open(browser, (out / "index.html").as_uri(), scheme="dark")
    bg = page.evaluate("getComputedStyle(document.body).backgroundColor")
    assert bg == "rgb(11, 11, 11)"
    page.click(".theme-toggle")
    assert page.evaluate("document.documentElement.getAttribute('data-theme')") == "light"
    assert page.evaluate("getComputedStyle(document.body).backgroundColor") == "rgb(249, 249, 249)"
    assert problems == []


@pytest.mark.parametrize("rel", ["index.html", "course/stat-1010.html"])
def test_fits_phone_width(site, browser, rel):
    _, out = site
    for scheme in ("light", "dark"):
        page, problems = _open(browser, (out / rel).as_uri(), width=375, scheme=scheme)
        assert problems == []
        assert page.evaluate("document.documentElement.scrollWidth") <= 375


def test_course_page_lesson_table(site, browser):
    _, out = site
    page, problems = _open(browser, (out / "course" / "stat-1010.html").as_uri())
    assert problems == []
    rows = page.locator('[data-test="lessons"] tbody tr')
    assert rows.count() == 3
    assert "Balanced after supplement" in rows.nth(1).inner_text()
    assert "High" in rows.nth(1).inner_text()
    assert "Not planned" in rows.nth(2).inner_text()


def test_serve_mode(tmp_path):
    import subprocess
    import urllib.request

    core, db = scenario.build(tmp_path)
    del core
    env = dict(os.environ, STUDY_TIME_CONFIG=str(tmp_path / "none.json"))
    cmd = [
        sys.executable,
        "-m",
        "study_time",
        "--db",
        str(db),
        "serve",
        "--port",
        "0",
        "--no-browser",
        "--out",
        str(tmp_path / "out"),
    ]
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, text=True, env=env)
    try:
        line = proc.stdout.readline()
        url = re.search(r"http://127\.0\.0\.1:\d+/index\.html", line).group(0)
        html = urllib.request.urlopen(url, timeout=10).read().decode()
        assert 'data-live="1"' in html and "Introductory Probability" in html
        v1 = json.loads(urllib.request.urlopen(url.replace("index.html", "data.json"), timeout=10).read())["version"]
        from study_time import _core

        _core.Core(str(db)).record_activity(json.dumps({"course_id": "stat-1010", "kind": "breakdown"}))
        v2 = json.loads(urllib.request.urlopen(url.replace("index.html", "data.json"), timeout=10).read())["version"]
        assert v1 != v2
    finally:
        proc.terminate()
        proc.wait(timeout=10)
