"""`study-time serve`: the dashboard on 127.0.0.1, rebuilt when the database changes.

Pages poll `/data.json`; when its `version` changes they swap in the new content
without a full reload. Only the loopback address is used.
"""

from __future__ import annotations

import json
import os
import threading
import webbrowser
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from .. import paths
from .render import build_site


def _db_version(db: str) -> str:
    parts = []
    for suffix in ("", "-wal"):
        try:
            st = os.stat(db + suffix)
            parts.append(f"{st.st_mtime_ns}:{st.st_size}")
        except OSError:
            parts.append("0")
    return "|".join(parts)


class _State:
    def __init__(self, engine, out: Path):
        self.engine = engine
        self.out = out
        self.version = ""
        self.lock = threading.Lock()

    def refresh(self) -> str:
        with self.lock:
            v = _db_version(self.engine.db_path)
            if v != self.version:
                build_site(self.engine.dashboard_data(), self.out, live=True)
                self.version = v
            return self.version


def serve(engine, port: int = 8765, out: str | None = None, open_browser: bool = True) -> None:
    target = paths.site_dir(out) / "live"
    state = _State(engine, target)
    state.refresh()

    class Handler(SimpleHTTPRequestHandler):
        def do_GET(self):  # noqa: N802 - http.server API
            if self.path.split("?")[0].endswith("/data.json"):
                body = json.dumps({"version": state.refresh()}).encode()
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.send_header("Cache-Control", "no-store")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)
                return
            state.refresh()
            super().do_GET()

        def log_message(self, *args):  # quiet
            pass

    httpd = ThreadingHTTPServer(("127.0.0.1", port), partial(Handler, directory=str(target)))
    url = f"http://127.0.0.1:{httpd.server_address[1]}/index.html"
    print(f"Study Time dashboard: {url}  (Ctrl+C to stop)", flush=True)
    if open_browser:
        threading.Timer(0.5, lambda: webbrowser.open(url)).start()
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        httpd.server_close()
