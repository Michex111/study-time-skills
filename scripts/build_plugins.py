#!/usr/bin/env python3
"""Generate plugins/ from the skill sources in src/.

    python scripts/build_plugins.py          write plugins/ (and the extra copies)
    python scripts/build_plugins.py --check  exit 1 if plugins/ differs from a fresh build

Layout of the sources:

    src/build.json                 which shared files each skill uses, plugin metadata folders
    src/skills/<skill>/SKILL.md    the skill, with YAML frontmatter
    src/skills/<skill>/*.md        the skill's own reference files
    src/shared/*.md                files shared by several skills
    src/bundle/SKILL.md            the router of the all-in-one study-time skill
    src/plugins/<plugin>/          plugin metadata copied as is (.claude-plugin/plugin.json, .mcp.json)

Outputs:

    plugins/study-time-suite/skills/<skill>/   SKILL.md, own files, copies of the shared files it uses
    plugins/study-time/skills/study-time/      router SKILL.md, <skill>.md (body without frontmatter),
                                               every shared file and every own file
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "src"
PLUGINS = ROOT / "plugins"
SUITE = "study-time-suite"
BUNDLE = "study-time"


def strip_frontmatter(text: str) -> str:
    """Return the SKILL.md body: drop the leading '---' block and the blank lines after it."""
    text = text.replace("\r\n", "\n")
    if not text.startswith("---\n"):
        return text
    end = text.find("\n---\n", 4)
    if end < 0:
        raise ValueError("unterminated frontmatter")
    return text[end + len("\n---\n") :].lstrip("\n")


def read(path: Path) -> bytes:
    return path.read_bytes()


def build() -> dict[Path, bytes]:
    """Return every generated file, keyed by its path relative to the repository root."""
    cfg = json.loads((SRC / "build.json").read_text(encoding="utf-8"))
    out: dict[Path, bytes] = {}
    shared_dir = SRC / "shared"
    bundle_dir = Path("plugins") / BUNDLE / "skills" / BUNDLE

    out[bundle_dir / "SKILL.md"] = read(SRC / "bundle" / "SKILL.md")
    for shared in sorted(shared_dir.glob("*.md")):
        out[bundle_dir / shared.name] = read(shared)

    for skill, shared_files in cfg["skills"].items():
        skill_src = SRC / "skills" / skill
        if not (skill_src / "SKILL.md").is_file():
            raise FileNotFoundError(f"{skill_src}/SKILL.md is missing")
        suite_dir = Path("plugins") / SUITE / "skills" / skill
        skill_md = read(skill_src / "SKILL.md")
        out[suite_dir / "SKILL.md"] = skill_md
        out[bundle_dir / f"{skill}.md"] = strip_frontmatter(skill_md.decode("utf-8")).encode("utf-8")
        for own in sorted(p for p in skill_src.iterdir() if p.is_file() and p.name != "SKILL.md"):
            out[suite_dir / own.name] = read(own)
            key = bundle_dir / own.name
            if key in out and out[key] != read(own):
                raise ValueError(f"two skills ship different copies of {own.name}")
            out[key] = read(own)
        for name in shared_files:
            out[suite_dir / name] = read(shared_dir / name)

    for plugin, folder in cfg.get("plugin_files", {}).items():
        base = ROOT / folder
        if base.is_dir():
            for f in sorted(p for p in base.rglob("*") if p.is_file()):
                out[Path("plugins") / plugin / f.relative_to(base)] = read(f)

    for dest, source in cfg.get("extra_copies", {}).items():
        out[Path(dest)] = read(ROOT / source)
    return out


def managed_existing(cfg_extra: dict) -> set[Path]:
    """Files currently on disk that the generator owns (so stale ones can be found)."""
    found = set()
    if PLUGINS.is_dir():
        for p in PLUGINS.rglob("*"):
            if p.is_file():
                found.add(p.relative_to(ROOT))
    for dest in cfg_extra:
        if (ROOT / dest).is_file():
            found.add(Path(dest))
    return found


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", action="store_true", help="only compare; exit 1 on any difference")
    args = ap.parse_args()

    cfg = json.loads((SRC / "build.json").read_text(encoding="utf-8"))
    want = build()
    have = managed_existing(cfg.get("extra_copies", {}))
    changed = sorted(p for p, data in want.items() if not (ROOT / p).is_file() or (ROOT / p).read_bytes() != data)
    stale = sorted(have - set(want))

    if args.check:
        for p in changed:
            print(f"out of date: {p.as_posix()}")
        for p in stale:
            print(f"not generated: {p.as_posix()}")
        if changed or stale:
            print("plugins/ does not match src/. Run: python scripts/build_plugins.py", file=sys.stderr)
            return 1
        print(f"plugins/ is up to date ({len(want)} files)")
        return 0

    for p in changed:
        (ROOT / p).parent.mkdir(parents=True, exist_ok=True)
        (ROOT / p).write_bytes(want[p])
        print(f"wrote {p.as_posix()}")
    for p in stale:
        (ROOT / p).unlink()
        print(f"removed {p.as_posix()}")
    print(f"done: {len(changed)} written, {len(stale)} removed, {len(want)} generated files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
