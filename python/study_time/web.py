"""Website context gathering for study-planner's research steps (P6a, P9, P11) and answer (A3).

Claude finds pages with its own web search; this module reads them cheaply:

1. **Source policy.** Each URL is checked against approved-sources.md: on the list
   (APPROVED, with its grade), on the do-not-use list (BLOCKED, never fetched), or
   UNLISTED (usable only after the vetting check, then recorded as VETTED).
2. **Polite fetch.** robots.txt is respected, one request per page, size and time limits,
   a clear user agent. HTML, PDF and plain text are supported.
3. **Readable text only.** Navigation, scripts, ads and footers are dropped; headings,
   lists, tables, code and TeX maths are kept as compact Markdown.
4. **Focus and budget.** The page is split into numbered sections. With keywords, the
   sections that mention them are kept (plus the opening), in page order, within
   `max_tokens_per_page`. The outline of every section is returned so one more section
   can be read later with `section=n`, from the cache, at no fetch cost.
5. **Cache.** Pages are stored in the Study Time database for 30 days, so the same
   page is never fetched (or paid for in tokens) twice.
6. **Ready reference line.** Each opened page comes back with a `reference.REFn` value
   in the memory schema's form, plus author and date to help the vetting check.
"""

from __future__ import annotations

import json
import re
import urllib.error
import urllib.parse
import urllib.request
import urllib.robotparser
from functools import lru_cache
from html import unescape
from html.parser import HTMLParser
from pathlib import Path
from typing import Any

from . import _core

DATA = Path(__file__).resolve().parent / "data"

# Section G of approved-sources.md names these services; they are never fetched.
BLOCKED_DOMAINS = {
    "chegg.com", "coursehero.com", "bartleby.com", "numerade.com", "brainly.com", "brainly.in", "studocu.com",
    "scribd.com", "docsity.com", "studylib.net", "transtutors.com", "studypool.com", "examtopics.com",
}  # fmt: skip
POINTER_ONLY = {"quora.com", "quizlet.com", "tiktok.com", "instagram.com", "facebook.com", "x.com", "twitter.com"}
ACADEMIC_SUFFIXES = (".edu", ".ac.uk", ".edu.au", ".ac.nz", ".ac.za")


# ---------------------------------------------------------------- source policy


@lru_cache(maxsize=1)
def approved_entries() -> list[tuple[str, str, str]]:
    """(domain or domain/path prefix, grade, section) from approved-sources.md."""
    try:
        text = (DATA / "approved-sources.md").read_text(encoding="utf-8")
    except OSError:
        return []
    out: list[tuple[str, str, str]] = []
    section = ""
    for line in text.splitlines():
        if line.startswith("#"):
            section = line.lstrip("# ").strip()
            if section.startswith("G."):
                break
            continue
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        grade = next((c for c in cells if c in ("A", "B", "C")), "")
        if "Quora" in line:
            grade = "C"
        if section.startswith("D.") and not grade:
            grade = "C"  # student voice: pointer to difficulty, facts need confirming
        for cell in cells:
            for m in re.finditer(r"\b((?:[a-z0-9-]+\.)+[a-z]{2,}(?:/[A-Za-z0-9_~./-]*[A-Za-z0-9_~-])?)", cell):
                dom = m.group(1).lower()
                if "." in dom.split("/")[0] and not dom.endswith((".md", ".pdf")):
                    out.append((dom, grade, section))
    return out


def classify(url: str) -> dict[str, Any]:
    p = urllib.parse.urlparse(url)
    host = (p.hostname or "").lower().removeprefix("www.")
    path = p.path or "/"

    def on(domain: str) -> bool:
        return host == domain or host.endswith("." + domain)

    for b in BLOCKED_DOMAINS:
        if on(b):
            return {"list": "BLOCKED", "grade": "", "section": "G. Do not use", "site": host}
    best = None
    for entry, grade, section in approved_entries():
        dom, _, prefix = entry.partition("/")
        if on(dom) and (not prefix or path.lstrip("/").startswith(prefix)):
            if best is None or len(entry) > len(best[0]):
                best = (entry, grade, section)
    if best:
        return {"list": "APPROVED", "grade": best[1] or "B", "section": best[2], "site": host}
    if host.endswith(ACADEMIC_SUFFIXES):
        return {"list": "APPROVED", "grade": "A", "section": "A. University course pages", "site": host}
    if any(on(d) for d in POINTER_ONLY):
        return {"list": "UNLISTED", "grade": "C", "section": "pointer only, never a source of facts", "site": host}
    return {"list": "UNLISTED", "grade": "", "section": "", "site": host}


# ---------------------------------------------------------------- extraction

SKIP_TAGS = {"script", "style", "noscript", "nav", "header", "footer", "aside", "form", "svg", "button", "iframe",
             "select", "template", "canvas", "dialog"}  # fmt: skip
BLOCK_TAGS = {"p", "div", "section", "article", "main", "br", "tr", "table", "ul", "ol", "dl", "dd", "dt",
              "blockquote", "figure", "figcaption", "hr", "body"}  # fmt: skip
VOID_TAGS = {
    "area",
    "base",
    "br",
    "col",
    "embed",
    "hr",
    "img",
    "input",
    "link",
    "meta",
    "param",
    "source",
    "track",
    "wbr",
}
NOISE_RE = re.compile(r"(cookie|consent|banner|newsletter|subscribe|share|social|advert|promo|related|sidebar|"
                      r"comment-form|breadcrumb|skip-link|popup|modal|menu)", re.I)  # fmt: skip


class _Reader(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.out: list[str] = []
        self.skip = 0
        self.stack: list[tuple[str, bool]] = []
        self.title = ""
        self.meta: dict[str, str] = {}
        self._in_title = False
        self._pre = 0
        self._math = False
        self._annot = False
        self._mathml = 0
        self._math_alt = ""
        self._math_tex: list[str] = []
        self._math_text: list[str] = []
        self.main_depth: int | None = None
        self.main_parts: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        a = {k: (v or "") for k, v in attrs}
        if tag == "meta":
            key = (a.get("name") or a.get("property") or "").lower()
            if key in ("author", "article:author", "og:title", "article:published_time", "date", "citation_date",
                       "dc.date", "citation_author", "description", "og:site_name"):  # fmt: skip
                self.meta.setdefault(key, a.get("content", ""))
            return
        if tag == "title":
            self._in_title = True
        if tag == "time" and a.get("datetime"):
            self.meta.setdefault("time", a["datetime"])
        if tag == "script" and "math/tex" in a.get("type", ""):
            self._math = True
            self.out.append(" $")
            return
        if tag == "math":
            # MathML: keep only its TeX (annotation, else alttext); drop the presentation text.
            if self._mathml == 0:
                self._math_alt = a.get("alttext", "")
                self._math_tex = []
                self._math_text = []
                if not self._math_alt and a.get("data-mw"):
                    try:
                        self._math_alt = json.loads(a["data-mw"]).get("body", {}).get("extsrc", "")
                    except ValueError:
                        pass
            self._mathml += 1
            return
        if self._mathml:
            if tag == "annotation" and "tex" in a.get("encoding", ""):
                self._annot = True
            return
        if tag in VOID_TAGS:  # never closed, so never pushed on the stack
            if not self.skip:
                if tag in ("br", "hr"):
                    self.out.append("\n")
                elif tag == "img" and a.get("alt"):
                    alt = a["alt"]
                    if alt.startswith("{\\displaystyle") or "math" in a.get("class", ""):
                        self.out.append(f" ${_clean_tex(alt)}$ ")
                    else:
                        self.out.append(f" [image: {alt}] ")
            return
        noisy = bool(NOISE_RE.search(a.get("class", "") + " " + a.get("id", ""))) and tag not in (
            "html",
            "main",
            "article",
            "body",
        )
        hidden = (
            a.get("hidden") is not None
            or "display:none" in a.get("style", "").replace(" ", "")
            or a.get("aria-hidden") == "true"
        )
        skip_this = tag in SKIP_TAGS or noisy or hidden
        if tag in ("math",):
            skip_this = False
        self.stack.append((tag, skip_this))
        if skip_this:
            self.skip += 1
            return
        if self.skip:
            return
        if tag in ("main", "article") or a.get("role") == "main":
            if self.main_depth is None:
                self.main_depth = len(self.stack)
                self.main_parts.append(f"\x00{len(self.out)}")
        if re.fullmatch(r"h[1-6]", tag):
            self.out.append("\n\n" + "#" * int(tag[1]) + " ")
        elif tag == "li":
            self.out.append("\n- ")
        elif tag in ("td", "th"):
            self.out.append(" | ")
        elif tag == "pre":
            self._pre += 1
            self.out.append("\n```\n")
        elif tag == "code" and not self._pre:
            self.out.append("`")
        elif tag in BLOCK_TAGS:
            self.out.append("\n")

    def handle_endtag(self, tag: str) -> None:
        if tag == "title":
            self._in_title = False
        if tag == "script" and self._math:
            self._math = False
            self.out.append("$ ")
            return
        if tag == "math" and self._mathml:
            self._mathml -= 1
            if self._mathml == 0 and not self.skip:
                tex = _clean_tex("".join(self._math_tex) or self._math_alt) or " ".join(self._math_text).strip()
                if tex:
                    self.out.append(f" ${tex}$ ")
            return
        if self._mathml:
            if tag == "annotation":
                self._annot = False
            return
        # Pop to the matching open tag (HTML is often unbalanced).
        for i in range(len(self.stack) - 1, -1, -1):
            if self.stack[i][0] == tag:
                for _t, skipped in self.stack[i:]:
                    if skipped:
                        self.skip -= 1
                if self.main_depth is not None and i + 1 <= self.main_depth and not self.skip:
                    self.main_parts.append(f"\x01{len(self.out)}")
                    self.main_depth = None
                del self.stack[i:]
                break
        else:
            return
        if self.skip:
            return
        if tag == "pre":
            self._pre = max(0, self._pre - 1)
            self.out.append("\n```\n")
        elif tag == "code" and not self._pre:
            self.out.append("`")
        elif re.fullmatch(r"h[1-6]", tag) or tag in BLOCK_TAGS or tag == "li":
            self.out.append("\n")

    def handle_data(self, data: str) -> None:
        if self._in_title:
            self.title += data
            return
        if self._mathml:
            if self._annot:
                self._math_tex.append(data)
            elif data.strip():
                self._math_text.append(data.strip())
            return
        if self._math:
            self.out.append(data.strip())
            return
        if self.skip:
            return
        self.out.append(data if self._pre else re.sub(r"\s+", " ", data))


def _clean_tex(tex: str) -> str:
    tex = tex.strip()
    m = re.fullmatch(r"\{\\displaystyle\s*(.*)\}", tex, re.S)
    if m:
        tex = m.group(1)
    return re.sub(r"\s+", " ", tex).strip()


def _tidy(text: str) -> str:
    text = unescape(text)
    lines = []
    for ln in text.split("\n"):
        ln = re.sub(r"[ \t]+", " ", ln).strip()
        ln = re.sub(r"^\|\s*", "", ln)
        if ln in ("[edit]", "edit", "[ edit ]"):
            continue
        lines.append(ln)
    text = "\n".join(lines)
    text = re.sub(r"\n- \n", "\n", text)
    text = re.sub(r"\n{3,}", "\n\n", text)
    return text.strip()


def html_to_markdown(html: str) -> tuple[str, str, dict[str, str]]:
    r = _Reader()
    try:
        r.feed(html)
        r.close()
    except Exception:  # noqa: BLE001 - a broken page still gives what was read
        pass
    full = "".join(r.out)
    text = full
    # Prefer the <main>/<article> region when it holds most of the content.
    marks = [m for m in r.main_parts]
    if marks and marks[0].startswith("\x00"):
        start = int(marks[0][1:])
        end = next((int(m[1:]) for m in marks[1:] if m.startswith("\x01")), len(r.out))
        main = "".join(r.out[start:end])
        if len(main.strip()) > 400:
            text = main
    title = _tidy(r.meta.get("og:title") or r.title)
    return _tidy(text), title, r.meta


def split_sections(md: str) -> list[dict[str, Any]]:
    """Sections start at Markdown headings; long runs without headings are cut about every 400 tokens."""
    sections: list[dict[str, Any]] = []
    cur_head, cur = "Opening", []
    for line in md.split("\n"):
        if re.match(r"#{1,6} ", line) and cur:
            sections.append({"heading": cur_head, "text": "\n".join(cur).strip()})
            cur_head, cur = line.lstrip("#").strip(), [line]
        else:
            if re.match(r"#{1,6} ", line):
                cur_head = line.lstrip("#").strip()
            cur.append(line)
            if sum(len(x) for x in cur) > 1600 and line == "":
                sections.append({"heading": cur_head, "text": "\n".join(cur).strip()})
                cur_head, cur = cur_head + " (cont.)", []
    if cur:
        sections.append({"heading": cur_head, "text": "\n".join(cur).strip()})
    sections = [s for s in sections if s["text"]]
    for i, s in enumerate(sections, 1):
        s["n"] = i
        s["tokens"] = _core.estimate_tokens(s["text"])
    return sections


def _stem(w: str) -> str:
    w = w.lower()
    for suf in ("ations", "ation", "ings", "ing", "ies", "es", "s", "ed"):
        if len(w) > len(suf) + 3 and w.endswith(suf):
            return w[: -len(suf)]
    return w


def focus(sections: list[dict[str, Any]], keywords: list[str], budget: int) -> tuple[list[dict[str, Any]], bool]:
    """Pick sections within the budget: the opening, then the best keyword matches, in page order."""
    if not sections:
        return [], False
    stems = [_stem(w) for k in keywords for w in re.findall(r"\w+", k) if len(w) > 2]
    if stems:
        scored = []
        for s in sections:
            low = s["text"].lower()
            hits = sum(low.count(st) for st in stems)
            head = sum(3 for st in stems if st in s["heading"].lower())
            scored.append(((hits + head) / (1 + s["tokens"] / 400), s))
        ranked = [s for score, s in sorted(scored, key=lambda x: -x[0]) if score > 0]
        order = [sections[0]] + [s for s in ranked if s is not sections[0]]
    else:
        order = list(sections)
    chosen, used = [], 0
    for s in order:
        if used + s["tokens"] > budget:
            if not chosen:  # always give something: cut the first section to the budget
                cut = dict(s, text=s["text"][: budget * 4], tokens=budget, cut=True)
                chosen.append(cut)
                used = budget
            continue
        chosen.append(s)
        used += s["tokens"]
    chosen.sort(key=lambda s: s["n"])
    truncated = sum(s["tokens"] for s in sections) > used
    return chosen, truncated


# ---------------------------------------------------------------- fetching


class _NoNetwork(Exception):
    pass


def _robots_allows(url: str, ua: str, timeout: float) -> bool:
    p = urllib.parse.urlparse(url)
    rp = urllib.robotparser.RobotFileParser()
    try:
        req = urllib.request.Request(f"{p.scheme}://{p.netloc}/robots.txt", headers={"User-Agent": ua})
        with urllib.request.urlopen(req, timeout=timeout) as r:  # noqa: S310 - http(s) only, checked by caller
            rp.parse(r.read(200_000).decode("utf-8", "replace").splitlines())
    except Exception:  # noqa: BLE001 - no robots.txt means allowed
        return True
    return rp.can_fetch(ua, url)


def fetch(url: str, cfg: dict[str, Any]) -> dict[str, Any]:
    ua = cfg.get("user_agent", "study-time-tools")
    timeout = float(cfg.get("timeout_seconds", 20))
    max_bytes = int(cfg.get("max_bytes", 5_000_000))
    if cfg.get("respect_robots", True) and not _robots_allows(url, ua, timeout):
        return {"ok": False, "error": "robots.txt does not allow automated reading of this page", "status": None}
    req = urllib.request.Request(
        url,
        headers={
            "User-Agent": ua,
            "Accept": "text/html,application/xhtml+xml,application/pdf,text/plain;q=0.9,*/*;q=0.5",
        },
    )
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:  # noqa: S310
            data = r.read(max_bytes + 1)
            ctype = r.headers.get("Content-Type", "")
            final = r.geturl()
            status = r.status
    except urllib.error.HTTPError as e:
        return {"ok": False, "error": f"HTTP {e.code}: the page did not open", "status": e.code}
    except (urllib.error.URLError, TimeoutError, OSError) as e:
        return {"ok": False, "error": f"could not reach the page ({getattr(e, 'reason', e)})", "status": None}
    if len(data) > max_bytes:
        data = data[:max_bytes]
    return {"ok": True, "bytes": data, "content_type": ctype, "final_url": final, "status": status}


def to_text(raw: dict[str, Any]) -> tuple[str, str, dict[str, str]]:
    ctype = raw["content_type"].lower()
    data: bytes = raw["bytes"]
    if "pdf" in ctype or data[:5] == b"%PDF-":
        import io

        from pypdf import PdfReader

        reader = PdfReader(io.BytesIO(data))
        pages = [(p.extract_text() or "").strip() for p in reader.pages]
        meta = {}
        try:
            info = reader.metadata or {}
            meta = {"author": str(info.get("/Author", "") or ""), "date": str(info.get("/CreationDate", "") or "")}
            title = str(info.get("/Title", "") or "")
        except Exception:  # noqa: BLE001
            title = ""
        text = "\n\n".join(f"## Page {i}\n{t}" for i, t in enumerate(pages, 1) if t)
        return text, title, meta
    m = re.search(r"charset=([\w-]+)", ctype)
    enc = m.group(1) if m else "utf-8"
    try:
        html = data.decode(enc, "replace")
    except LookupError:
        html = data.decode("utf-8", "replace")
    if "html" in ctype or "<html" in html[:2000].lower():
        return html_to_markdown(html)
    return _tidy(html), "", {}


# ---------------------------------------------------------------- the tool


def _reference(title: str, url: str, policy: dict[str, Any]) -> str:
    lst = "APPROVED" if policy["list"] == "APPROVED" else "VETTED"
    return f"{title or policy['site']} | url: {url} | site: {policy['site']} | list: {lst} | used.for: <objective, difficulty, supplement or question> | opened: YES"


def gather(
    engine,
    urls: list[str],
    keywords: list[str],
    max_tokens_per_page: int = 1200,
    refresh: bool = False,
    section: int | None = None,
) -> dict[str, Any]:
    from .engine import ToolError, _j

    if not urls:
        raise ToolError("INVALID_INPUT", "pass at least one URL", "Find pages with web search first.")
    if len(urls) > 8:
        raise ToolError(
            "INVALID_INPUT", "at most 8 URLs per call", "Split the list; read the most promising pages first."
        )
    cfg = engine.cfg.get("web", {})
    max_age = float(cfg.get("max_age_days", 30))
    budget = max(200, min(int(max_tokens_per_page), 6000))
    pages = []
    for url in urls:
        url = url.strip()
        if not re.match(r"https?://", url):
            pages.append({"url": url, "ok": False, "error": "only http and https URLs are read"})
            continue
        policy = classify(url)
        if policy["list"] == "BLOCKED":
            pages.append(
                {
                    "url": url,
                    "ok": False,
                    "list": "BLOCKED",
                    "error": "on the do-not-use list (approved-sources.md section G): not fetched. Find another source.",
                }
            )
            continue
        cached = None if refresh else _j(engine.core.web_cache_get, url, max_age)
        if cached:
            text, title, meta = cached["text"], cached.get("title") or "", cached.get("meta") or {}
            final_url = cached.get("final_url") or url
            cache_state = f"hit ({cached['age_days']} days old)"
        else:
            raw = fetch(url, cfg)
            if not raw["ok"]:
                pages.append({"url": url, "ok": False, "list": policy["list"], "error": raw["error"]})
                continue
            try:
                text, title, meta = to_text(raw)
            except Exception as e:  # noqa: BLE001
                pages.append(
                    {
                        "url": url,
                        "ok": False,
                        "list": policy["list"],
                        "error": f"could not read the content ({type(e).__name__})",
                    }
                )
                continue
            final_url = raw["final_url"]
            if not text.strip():
                pages.append(
                    {
                        "url": url,
                        "ok": False,
                        "list": policy["list"],
                        "error": "no readable text (the page may need JavaScript or a login)",
                    }
                )
                continue
            entry = {"url": url, "final_url": final_url, "status": raw["status"], "content_type": raw["content_type"],
                     "title": title, "site": policy["site"], "text": text, "meta": meta}  # fmt: skip
            _j(engine.core.web_cache_put, json.dumps(entry))
            cache_state = "miss (fetched now)"
        sections = split_sections(text)
        if section is not None:
            chosen = [s for s in sections if s["n"] == section]
            truncated = len(sections) > 1
        else:
            chosen, truncated = focus(sections, keywords, budget)
        body = "\n\n".join(f"[section {s['n']}]\n{s['text']}" for s in chosen)
        outline = [f"{s['n']}. {s['heading'][:60]} (~{s['tokens']}t){' *' if s in chosen else ''}" for s in sections]
        page = {
            "url": final_url,
            "ok": True,
            "title": title,
            "list": policy["list"],
            "grade": policy["grade"],
            "policy_note": policy["section"]
            if policy["list"] == "APPROVED"
            else "Not on the approved list: use it only if it passes the vetting check (approved-sources.md section H), then record it as VETTED.",
            "author": meta.get("author") or meta.get("citation_author") or meta.get("article:author") or "",
            "published": meta.get("article:published_time")
            or meta.get("citation_date")
            or meta.get("date")
            or meta.get("time")
            or "",
            "cache": cache_state,
            "tokens_total": sum(s["tokens"] for s in sections),
            "tokens_returned": _core.estimate_tokens(body),
            "text": body,
            "reference": _reference(title, final_url, policy),
        }
        if truncated:
            page["sections"] = outline
            page["more"] = "Sections marked * are included. Read another with section=<n> (served from the cache)."
        pages.append(page)
    return {"pages": pages, "opened": sum(1 for p in pages if p.get("ok"))}
