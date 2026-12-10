#!/usr/bin/env python3
"""Render every mermaid flowchart in src/ with mmdc, so a broken chart fails loudly.

    python scripts/check_flowcharts.py [--mmdc PATH] [--chrome PATH]

Needs @mermaid-js/mermaid-cli (npm i -g @mermaid-js/mermaid-cli). Exit 1 on any failure.
"""

from __future__ import annotations

import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--mmdc", default=shutil.which("mmdc") or "mmdc")
    ap.add_argument("--chrome", help="Chrome or Chromium binary for puppeteer")
    args = ap.parse_args()
    charts = []
    for md in sorted((ROOT / "src").rglob("*.md")):
        for i, m in enumerate(re.finditer(r"```mermaid\n(.*?)```", md.read_text(encoding="utf-8"), re.S)):
            charts.append((md.relative_to(ROOT), i, m.group(1)))
    failed = 0
    with tempfile.TemporaryDirectory() as tmp:
        cfg = Path(tmp) / "puppeteer.json"
        cfg.write_text(
            json.dumps({"args": ["--no-sandbox"], **({"executablePath": args.chrome} if args.chrome else {})})
        )
        for path, i, chart in charts:
            src = Path(tmp) / "chart.mmd"
            src.write_text(chart, encoding="utf-8")
            out = Path(tmp) / "chart.svg"
            r = subprocess.run(
                [args.mmdc, "-q", "-i", str(src), "-o", str(out), "-p", str(cfg)], capture_output=True, text=True
            )
            ok = r.returncode == 0 and out.exists() and out.stat().st_size > 1000
            print(f"{'ok  ' if ok else 'FAIL'} {path} chart {i + 1}")
            if not ok:
                failed += 1
                print(r.stderr[-800:], file=sys.stderr)
            out.unlink(missing_ok=True)
    print(f"{len(charts) - failed} of {len(charts)} flowcharts render")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
