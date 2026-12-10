"""Where Study Time keeps its database, generated pages and configuration."""

from __future__ import annotations

import copy
import json
import os
from datetime import datetime
from pathlib import Path
from typing import Any

from platformdirs import user_config_dir, user_data_dir

APP = "study-time"

DEFAULT_CONFIG: dict[str, Any] = {
    # Each chat works on one course. Asking about another course returns a
    # "start a new chat" error, which keeps every chat's context small.
    "one_course_per_chat": True,
    # Shown in the dashboard header. Left blank when not set.
    "student_name": "",
    # Memory file backups kept in <course folder>/.study-time/backups/.
    "keep_backups": 20,
    # Share of quiz and test questions aimed at the top weak points.
    "weak_point_share": 0.3,
    "analytics": {
        "half_life_days": 14.0,
        "mastery_threshold": 0.6,
        "min_evidence": 2,
        "trouble_window": 5,
        "trouble_misses": 2,
        "trend_window_days": 14,
        "trend_delta": 0.1,
    },
    "web": {
        "max_age_days": 30,
        "timeout_seconds": 20,
        "max_bytes": 5_000_000,
        "respect_robots": True,
        "user_agent": "study-time-tools/0.2 (+https://github.com/Michex111/study-time-skills; educational research)",
    },
}


def data_dir() -> Path:
    """`<user data dir>/study-time` (on Windows `%LOCALAPPDATA%\\study-time`)."""
    override = os.environ.get("STUDY_TIME_HOME")
    if override:
        return Path(override)
    return Path(user_data_dir(APP, appauthor=False, roaming=False))


def db_path(explicit: str | os.PathLike[str] | None = None) -> Path:
    if explicit:
        return Path(explicit)
    env = os.environ.get("STUDY_TIME_DB")
    if env:
        return Path(env)
    return data_dir() / "study-time.db"


def site_dir(explicit: str | os.PathLike[str] | None = None) -> Path:
    return Path(explicit) if explicit else data_dir() / "site"


def config_path() -> Path:
    env = os.environ.get("STUDY_TIME_CONFIG")
    if env:
        return Path(env)
    return Path(user_config_dir(APP, appauthor=False, roaming=True)) / "config.json"


def _merge(base: dict[str, Any], extra: dict[str, Any]) -> dict[str, Any]:
    out = copy.deepcopy(base)
    for k, v in extra.items():
        if isinstance(v, dict) and isinstance(out.get(k), dict):
            out[k] = _merge(out[k], v)
        else:
            out[k] = v
    return out


def load_config() -> dict[str, Any]:
    """Defaults merged with the user's config.json (a missing or broken file means defaults)."""
    p = config_path()
    try:
        user = json.loads(p.read_text(encoding="utf-8"))
        if not isinstance(user, dict):
            user = {}
    except (OSError, ValueError):
        user = {}
    return _merge(DEFAULT_CONFIG, user)


def local_offset_minutes() -> int:
    off = datetime.now().astimezone().utcoffset()
    return int(off.total_seconds() // 60) if off else 0


def analytics_config(cfg: dict[str, Any]) -> str:
    """The analytics settings as the JSON the core expects, with today's local offset."""
    a = dict(cfg.get("analytics", {}))
    a["tz_offset_minutes"] = local_offset_minutes()
    return json.dumps(a)
