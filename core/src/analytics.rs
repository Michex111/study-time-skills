//! Mastery, weak points, trends, streaks, heatmap counts and the review schedule.
//!
//! Everything is computed from the database with an explicit clock (`now`) and a
//! time-zone offset, so tests can fix both. Starting definitions (plan section 5.1),
//! all tunable through [`AnalyticsConfig`]:
//!
//! * mastery: recency-weighted share of marks (half-life 14 days); shown with 2+ pieces of evidence;
//! * weak point: mastery below 0.6 with 2+ evidence, or a trouble item missed 2+ times in its last 5;
//!   ranked by `(1 - mastery) x lesson time_weight x recency`;
//! * trend: last 14 days against the 14 before; a change of 0.1 or more is labelled;
//! * streak: consecutive local days with an activity;
//! * heatmap: counts per day over 52 weeks, 5 levels from quantiles of the student's own counts;
//! * review: an SM-2 variant per objective and trouble item.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::Result;
use crate::memory::model::lesson_number;
use crate::store::{parse_ts, ts, Store};

/// (time, score) pairs per (course, target).
type Series = BTreeMap<(String, String), Vec<(DateTime<Utc>, f64)>>;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct AnalyticsConfig {
    pub half_life_days: f64,
    pub mastery_threshold: f64,
    pub min_evidence: usize,
    pub trouble_window: usize,
    pub trouble_misses: usize,
    pub trend_window_days: i64,
    pub trend_delta: f64,
    /// Minutes east of UTC for "local" days (streaks, heatmap, due today).
    pub tz_offset_minutes: i32,
}

impl Default for AnalyticsConfig {
    fn default() -> Self {
        AnalyticsConfig {
            half_life_days: 14.0,
            mastery_threshold: 0.6,
            min_evidence: 2,
            trouble_window: 5,
            trouble_misses: 2,
            trend_window_days: 14,
            trend_delta: 0.1,
            tz_offset_minutes: 0,
        }
    }
}

impl AnalyticsConfig {
    fn tz(&self) -> FixedOffset {
        FixedOffset::east_opt(self.tz_offset_minutes * 60).unwrap_or(FixedOffset::east_opt(0).unwrap())
    }
    pub fn local_date(&self, t: DateTime<Utc>) -> NaiveDate {
        t.with_timezone(&self.tz()).date_naive()
    }
}

/// One answered question as evidence for its objectives and trouble items.
#[derive(Debug, Clone)]
struct Evidence {
    course_id: String,
    lesson: Option<String>,
    targets_obj: Vec<String>,
    targets_trouble: Vec<String>,
    score: f64,
    at: DateTime<Utc>,
}

fn load_evidence(conn: &Connection, course_id: Option<&str>) -> Result<Vec<Evidence>> {
    let mut st = conn.prepare(
        "SELECT a.course_id, ai.lesson_id, ai.objectives, ai.trouble_items, ai.marks_awarded, ai.marks_total, ai.answered_at
         FROM attempt_item ai JOIN attempt a ON a.attempt_id = ai.attempt_id
         WHERE (?1 IS NULL OR a.course_id = ?1) ORDER BY ai.answered_at, ai.attempt_id, ai.position",
    )?;
    let rows = st.query_map(params![course_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, Option<String>>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, f64>(4)?,
            r.get::<_, f64>(5)?,
            r.get::<_, String>(6)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (c, l, o, t, a, m, at) = row?;
        out.push(Evidence {
            course_id: c,
            lesson: l,
            targets_obj: serde_json::from_str(&o).unwrap_or_default(),
            targets_trouble: serde_json::from_str(&t).unwrap_or_default(),
            score: if m > 0.0 { (a / m).clamp(0.0, 1.0) } else { 0.0 },
            at: parse_ts(&at).unwrap_or_else(Utc::now),
        });
    }
    Ok(out)
}

fn days(a: DateTime<Utc>, b: DateTime<Utc>) -> f64 {
    (a - b).num_seconds() as f64 / 86_400.0
}

/// Recency-weighted mean of (time, score) pairs.
pub fn weighted_mastery(points: &[(DateTime<Utc>, f64)], now: DateTime<Utc>, half_life: f64) -> Option<f64> {
    if points.is_empty() {
        return None;
    }
    let (mut num, mut den) = (0.0, 0.0);
    for (t, s) in points {
        let w = 0.5f64.powf(days(now, *t).max(0.0) / half_life.max(0.01));
        num += w * s;
        den += w;
    }
    Some(if den > 0.0 { num / den } else { 0.0 })
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// Trend of a series: mean of the last window against the window before it.
pub fn trend_label(
    points: &[(DateTime<Utc>, f64)],
    now: DateTime<Utc>,
    cfg: &AnalyticsConfig,
) -> Option<String> {
    let w = cfg.trend_window_days as f64;
    let recent: Vec<f64> = points
        .iter()
        .filter(|(t, _)| (0.0..w).contains(&days(now, *t)))
        .map(|p| p.1)
        .collect();
    let prior: Vec<f64> = points
        .iter()
        .filter(|(t, _)| (w..2.0 * w).contains(&days(now, *t)))
        .map(|p| p.1)
        .collect();
    if recent.is_empty() || prior.is_empty() {
        return None;
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let d = mean(&recent) - mean(&prior);
    Some(
        if d >= cfg.trend_delta - 1e-9 {
            "improving"
        } else if d <= -cfg.trend_delta + 1e-9 {
            "declining"
        } else {
            "steady"
        }
        .into(),
    )
}

/// Recompute the cached mastery table for one course.
pub fn refresh_mastery(
    store: &Store,
    course_id: &str,
    now: DateTime<Utc>,
    cfg: &AnalyticsConfig,
) -> Result<()> {
    let ev = load_evidence(store.conn(), Some(course_id))?;
    let mut by: BTreeMap<String, Vec<(DateTime<Utc>, f64)>> = BTreeMap::new();
    for e in &ev {
        for o in &e.targets_obj {
            by.entry(o.clone()).or_default().push((e.at, e.score));
        }
    }
    let tx = store.conn().unchecked_transaction()?;
    tx.execute("DELETE FROM mastery WHERE course_id = ?1", [course_id])?;
    for (target, pts) in by {
        let Some((lesson, obj)) = target.split_once('.') else {
            continue;
        };
        let m = weighted_mastery(&pts, now, cfg.half_life_days).map(round3);
        let last = pts.iter().map(|p| p.0).max().map(ts);
        tx.execute(
            "INSERT INTO mastery (course_id, lesson_id, objective_id, score, evidence_n, last_seen_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![course_id, lesson, obj, m, pts.len() as i64, last],
        )?;
    }
    tx.commit()?;
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct WeakPoint {
    pub course_id: String,
    /// objective or trouble
    pub kind: String,
    pub target_ref: String,
    pub lesson_id: String,
    pub lesson_title: Option<String>,
    /// For trouble items: tricky, forgettable or difficult.
    pub item_kind: Option<String>,
    pub text: Option<String>,
    pub mastery: Option<f64>,
    pub evidence_n: usize,
    /// Misses in the recent window (trouble items).
    pub recent_misses: Option<usize>,
    pub trend: Option<String>,
    pub last_seen_at: Option<String>,
    pub rank: f64,
    pub suggestion: String,
}

fn lesson_meta(conn: &Connection, course_id: &str, lesson: &str) -> Result<(Option<String>, f64)> {
    let row: Option<(Option<String>, Option<f64>)> = conn
        .query_row(
            "SELECT title, time_weight FROM lesson WHERE course_id = ?1 AND lesson_id = ?2",
            params![course_id, lesson],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    Ok(row.map(|(t, w)| (t, w.unwrap_or(1.0))).unwrap_or((None, 1.0)))
}

fn target_text(conn: &Connection, course_id: &str, target: &str) -> Result<(Option<String>, Option<String>)> {
    let Some((lesson, id)) = target.split_once('.') else {
        return Ok((None, None));
    };
    let obj: Option<String> = conn
        .query_row(
            "SELECT text FROM objective WHERE course_id = ?1 AND lesson_id = ?2 AND objective_id = ?3",
            params![course_id, lesson, id],
            |r| r.get(0),
        )
        .optional()?;
    if obj.is_some() {
        return Ok((obj, None));
    }
    let item: Option<(String, String)> = conn
        .query_row(
            "SELECT title, kind FROM item WHERE course_id = ?1 AND lesson_id = ?2 AND item_id = ?3",
            params![course_id, lesson, id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    Ok(match item {
        Some((t, k)) => (Some(t), Some(k)),
        None => (None, None),
    })
}

fn suggestion(lesson: &str) -> String {
    match lesson_number(lesson) {
        Some(n) => format!("/quiz-me lesson {n}"),
        None => "/quiz-me".into(),
    }
}

/// Ranked weak points. `scope` limits to lessons (empty: all).
pub fn weak_points(
    store: &Store,
    course_id: Option<&str>,
    scope: &[String],
    limit: usize,
    now: DateTime<Utc>,
    cfg: &AnalyticsConfig,
) -> Result<Vec<WeakPoint>> {
    let conn = store.conn();
    let ev = load_evidence(conn, course_id)?;
    let mut obj: Series = BTreeMap::new();
    let mut trouble: Series = BTreeMap::new();
    for e in &ev {
        for o in &e.targets_obj {
            obj.entry((e.course_id.clone(), o.clone()))
                .or_default()
                .push((e.at, e.score));
        }
        for t in &e.targets_trouble {
            trouble
                .entry((e.course_id.clone(), t.clone()))
                .or_default()
                .push((e.at, e.score));
        }
    }
    let in_scope = |target: &str| {
        scope.is_empty()
            || target
                .split_once('.')
                .is_some_and(|(l, _)| scope.iter().any(|s| s == l))
    };
    let mut out = Vec::new();
    for ((cid, target), pts) in &obj {
        if !in_scope(target) || pts.len() < cfg.min_evidence {
            continue;
        }
        let m = weighted_mastery(pts, now, cfg.half_life_days).unwrap_or(0.0);
        if m >= cfg.mastery_threshold {
            continue;
        }
        out.push(build(
            conn,
            cid,
            "objective",
            target,
            pts,
            Some(m),
            None,
            now,
            cfg,
        )?);
    }
    for ((cid, target), pts) in &trouble {
        if !in_scope(target) {
            continue;
        }
        let window: Vec<(DateTime<Utc>, f64)> = pts.iter().rev().take(cfg.trouble_window).cloned().collect();
        let misses = window.iter().filter(|p| p.1 < 0.5).count();
        if misses < cfg.trouble_misses {
            continue;
        }
        let m = window.iter().map(|p| p.1).sum::<f64>() / window.len() as f64;
        out.push(build(
            conn,
            cid,
            "trouble",
            target,
            pts,
            Some(m),
            Some(misses),
            now,
            cfg,
        )?);
    }
    out.sort_by(|a, b| {
        b.rank
            .partial_cmp(&a.rank)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.target_ref.cmp(&b.target_ref))
    });
    out.truncate(limit);
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn build(
    conn: &Connection,
    cid: &str,
    kind: &str,
    target: &str,
    pts: &[(DateTime<Utc>, f64)],
    mastery: Option<f64>,
    misses: Option<usize>,
    now: DateTime<Utc>,
    cfg: &AnalyticsConfig,
) -> Result<WeakPoint> {
    let lesson = target
        .split_once('.')
        .map(|(l, _)| l.to_string())
        .unwrap_or_default();
    let (title, weight) = lesson_meta(conn, cid, &lesson)?;
    let (text, item_kind) = target_text(conn, cid, target)?;
    let last = pts.iter().map(|p| p.0).max().unwrap_or(now);
    let recency = 0.5f64.powf(days(now, last).max(0.0) / cfg.half_life_days.max(0.01));
    let m = mastery.unwrap_or(0.0);
    Ok(WeakPoint {
        course_id: cid.to_string(),
        kind: kind.into(),
        target_ref: target.to_string(),
        suggestion: suggestion(&lesson),
        lesson_id: lesson,
        lesson_title: title,
        item_kind,
        text,
        mastery: mastery.map(round3),
        evidence_n: pts.len(),
        recent_misses: misses,
        trend: trend_label(pts, now, cfg),
        last_seen_at: Some(ts(last)),
        rank: round3((1.0 - m) * weight * recency),
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct ObjectiveProgress {
    pub objective_id: String,
    pub text: Option<String>,
    pub level: Option<i64>,
    /// `None` means not enough data (fewer than min_evidence answers).
    pub mastery: Option<f64>,
    pub evidence_n: usize,
    pub trend: Option<String>,
    pub last_seen_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonProgress {
    pub lesson_id: String,
    pub title: Option<String>,
    pub status: Option<String>,
    pub mastery: Option<f64>,
    pub evidence_n: usize,
    pub trend: Option<String>,
    pub objectives: Vec<ObjectiveProgress>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub course_id: String,
    pub mastery: Option<f64>,
    pub trend: Option<String>,
    pub lessons: Vec<LessonProgress>,
    pub note: String,
}

pub fn progress(
    store: &Store,
    course_id: &str,
    scope: &[String],
    now: DateTime<Utc>,
    cfg: &AnalyticsConfig,
) -> Result<Progress> {
    let conn = store.conn();
    let ev = load_evidence(conn, Some(course_id))?;
    let mut by: BTreeMap<String, Vec<(DateTime<Utc>, f64)>> = BTreeMap::new();
    let mut by_lesson: BTreeMap<String, Vec<(DateTime<Utc>, f64)>> = BTreeMap::new();
    let mut all: Vec<(DateTime<Utc>, f64)> = Vec::new();
    for e in &ev {
        for o in &e.targets_obj {
            by.entry(o.clone()).or_default().push((e.at, e.score));
        }
        if let Some(l) = &e.lesson {
            by_lesson.entry(l.clone()).or_default().push((e.at, e.score));
        }
        all.push((e.at, e.score));
    }
    let mut st =
        conn.prepare("SELECT lesson_id, title, status FROM lesson WHERE course_id = ?1 ORDER BY number")?;
    let lessons: Vec<(String, Option<String>, Option<String>)> = st
        .query_map([course_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut out = Vec::new();
    let mut lesson_masteries = Vec::new();
    for (lid, title, status) in lessons {
        if !scope.is_empty() && !scope.contains(&lid) {
            continue;
        }
        let mut ost = conn.prepare("SELECT objective_id, text, level FROM objective WHERE course_id = ?1 AND lesson_id = ?2 ORDER BY objective_id")?;
        let objs: Vec<(String, Option<String>, Option<i64>)> = ost
            .query_map(params![course_id, lid], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let mut ov = Vec::new();
        let mut ms = Vec::new();
        let mut n_total = 0;
        for (oid, text, level) in objs {
            let key = format!("{lid}.{oid}");
            let pts = by.get(&key).cloned().unwrap_or_default();
            n_total += pts.len();
            let m = (pts.len() >= cfg.min_evidence)
                .then(|| weighted_mastery(&pts, now, cfg.half_life_days))
                .flatten()
                .map(round3);
            if let Some(x) = m {
                ms.push(x);
            }
            ov.push(ObjectiveProgress {
                objective_id: oid,
                text,
                level,
                mastery: m,
                evidence_n: pts.len(),
                trend: trend_label(&pts, now, cfg),
                last_seen_at: pts.iter().map(|p| p.0).max().map(ts),
            });
        }
        let lm = (!ms.is_empty()).then(|| round3(ms.iter().sum::<f64>() / ms.len() as f64));
        if let Some(x) = lm {
            lesson_masteries.push(x);
        }
        let lpts = by_lesson.get(&lid).cloned().unwrap_or_default();
        out.push(LessonProgress {
            lesson_id: lid,
            title,
            status,
            mastery: lm,
            evidence_n: n_total,
            trend: trend_label(&lpts, now, cfg),
            objectives: ov,
        });
    }
    let overall = (!lesson_masteries.is_empty())
        .then(|| round3(lesson_masteries.iter().sum::<f64>() / lesson_masteries.len() as f64));
    Ok(Progress {
        course_id: course_id.to_string(),
        mastery: overall,
        trend: trend_label(&all, now, cfg),
        lessons: out,
        note: format!(
            "Mastery is shown only with at least {} answers; otherwise it is null (not enough data).",
            cfg.min_evidence
        ),
    })
}

/// SM-2 variant: update the review schedule of one target with a result from 0 to 1.
pub fn update_review(
    conn: &Connection,
    course_id: &str,
    target: &str,
    result: f64,
    at: DateTime<Utc>,
) -> Result<()> {
    let q: f64 = if result >= 0.9 {
        5.0
    } else if result >= 0.7 {
        4.0
    } else if result >= 0.5 {
        3.0
    } else {
        2.0
    };
    let cur: Option<(f64, f64, i64)> = conn
        .query_row(
            "SELECT ease, interval_days, reps FROM review WHERE course_id = ?1 AND target_ref = ?2",
            params![course_id, target],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let (ease, interval, reps) = cur.unwrap_or((2.5, 0.0, 0));
    let (interval, reps) = if q < 3.0 {
        (1.0, 0)
    } else {
        match reps {
            0 => (1.0, 1),
            1 => (6.0, 2),
            n => ((interval * ease).round().max(1.0), n + 1),
        }
    };
    let ease = (ease + 0.1 - (5.0 - q) * (0.08 + (5.0 - q) * 0.02)).max(1.3);
    let due = at + Duration::seconds((interval * 86_400.0) as i64);
    conn.execute(
        "INSERT INTO review (course_id, target_ref, ease, interval_days, reps, due_at, last_result, last_seen_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(course_id, target_ref) DO UPDATE SET ease = excluded.ease, interval_days = excluded.interval_days,
            reps = excluded.reps, due_at = excluded.due_at, last_result = excluded.last_result, last_seen_at = excluded.last_seen_at",
        params![course_id, target, round3(ease), interval, reps, ts(due), result, ts(at)],
    )?;
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct DueReview {
    pub course_id: String,
    pub target_ref: String,
    pub lesson_id: String,
    pub text: Option<String>,
    pub kind: Option<String>,
    pub due_at: String,
    pub overdue_days: i64,
    pub interval_days: f64,
    pub last_result: Option<f64>,
    pub suggestion: String,
}

/// Objectives and items due for review by the end of today (local time).
pub fn due_reviews(
    store: &Store,
    course_id: Option<&str>,
    now: DateTime<Utc>,
    cfg: &AnalyticsConfig,
    limit: usize,
) -> Result<Vec<DueReview>> {
    let conn = store.conn();
    let today = cfg.local_date(now);
    let end_local = today.succ_opt().unwrap_or(today).and_hms_opt(0, 0, 0).unwrap();
    let end_utc = end_local - Duration::minutes(cfg.tz_offset_minutes as i64);
    let end = DateTime::<Utc>::from_naive_utc_and_offset(end_utc, Utc);
    let mut st = conn.prepare(
        "SELECT course_id, target_ref, due_at, interval_days, last_result FROM review
         WHERE (?1 IS NULL OR course_id = ?1) AND due_at < ?2 ORDER BY due_at LIMIT ?3",
    )?;
    let rows: Vec<(String, String, String, f64, Option<f64>)> = st
        .query_map(params![course_id, ts(end), limit as i64], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut out = Vec::new();
    for (cid, target, due, interval, last) in rows {
        let (text, kind) = target_text(conn, &cid, &target)?;
        let lesson = target
            .split_once('.')
            .map(|(l, _)| l.to_string())
            .unwrap_or_default();
        let due_t = parse_ts(&due).unwrap_or(now);
        out.push(DueReview {
            course_id: cid,
            suggestion: suggestion(&lesson),
            lesson_id: lesson,
            target_ref: target,
            text,
            kind: Some(kind.unwrap_or_else(|| "objective".into())),
            overdue_days: (today - cfg.local_date(due_t)).num_days().max(0),
            due_at: due,
            interval_days: interval,
            last_result: last,
        });
    }
    Ok(out)
}

fn activity_days(
    conn: &Connection,
    course_id: Option<&str>,
    cfg: &AnalyticsConfig,
) -> Result<BTreeMap<NaiveDate, BTreeMap<String, i64>>> {
    let mut st =
        conn.prepare("SELECT kind, finished_at FROM activity WHERE (?1 IS NULL OR course_id = ?1)")?;
    let rows = st.query_map(params![course_id], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })?;
    let mut by: BTreeMap<NaiveDate, BTreeMap<String, i64>> = BTreeMap::new();
    for row in rows {
        let (kind, at) = row?;
        if let Some(t) = parse_ts(&at) {
            *by.entry(cfg.local_date(t)).or_default().entry(kind).or_default() += 1;
        }
    }
    Ok(by)
}

#[derive(Debug, Clone, Serialize)]
pub struct Streaks {
    pub current: i64,
    pub longest: i64,
    pub active_days: usize,
    pub last_active: Option<String>,
}

pub fn streaks(
    store: &Store,
    course_id: Option<&str>,
    now: DateTime<Utc>,
    cfg: &AnalyticsConfig,
) -> Result<Streaks> {
    let days_map = activity_days(store.conn(), course_id, cfg)?;
    let set: BTreeSet<NaiveDate> = days_map.keys().cloned().collect();
    let today = cfg.local_date(now);
    let mut longest = 0;
    let mut run = 0;
    let mut prev: Option<NaiveDate> = None;
    for d in &set {
        run = match prev {
            Some(p) if *d - p == Duration::days(1) => run + 1,
            _ => 1,
        };
        longest = longest.max(run);
        prev = Some(*d);
    }
    // The current streak counts today if active, else up to yesterday (like GitHub).
    let mut cur = 0;
    let mut d = if set.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    while set.contains(&d) {
        cur += 1;
        d -= Duration::days(1);
    }
    Ok(Streaks {
        current: cur,
        longest,
        active_days: set.len(),
        last_active: set.iter().next_back().map(|d| d.to_string()),
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct HeatDay {
    pub date: String,
    pub count: i64,
    pub level: u8,
    pub kinds: BTreeMap<String, i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Heatmap {
    pub start: String,
    pub end: String,
    /// Upper bounds of levels 1, 2 and 3 (level 4 is above the last).
    pub thresholds: Vec<i64>,
    pub total: i64,
    pub days: Vec<HeatDay>,
    pub years: Vec<i32>,
}

fn quantile(sorted: &[i64], q: f64) -> i64 {
    if sorted.is_empty() {
        return 0;
    }
    let pos = q * (sorted.len() - 1) as f64;
    sorted[pos.round() as usize]
}

/// Activity per day: the last 52 weeks (starting on a Sunday), or one calendar year.
pub fn heatmap(
    store: &Store,
    course_id: Option<&str>,
    year: Option<i32>,
    now: DateTime<Utc>,
    cfg: &AnalyticsConfig,
) -> Result<Heatmap> {
    let by = activity_days(store.conn(), course_id, cfg)?;
    let today = cfg.local_date(now);
    let (start, end) = match year {
        Some(y) => (
            NaiveDate::from_ymd_opt(y, 1, 1).unwrap_or(today),
            NaiveDate::from_ymd_opt(y, 12, 31).unwrap_or(today),
        ),
        None => {
            let s = today - Duration::days(364);
            (
                s - Duration::days(s.weekday().num_days_from_sunday() as i64),
                today,
            )
        }
    };
    let mut counts: Vec<i64> = by
        .values()
        .map(|k| k.values().sum::<i64>())
        .filter(|c| *c > 0)
        .collect();
    counts.sort_unstable();
    let thresholds = vec![
        quantile(&counts, 0.25),
        quantile(&counts, 0.5),
        quantile(&counts, 0.75),
    ];
    let mut days = Vec::new();
    let mut total = 0;
    let mut d = start;
    while d <= end {
        let kinds = by.get(&d).cloned().unwrap_or_default();
        let count: i64 = kinds.values().sum();
        total += count;
        let level = if count == 0 {
            0
        } else if count <= thresholds[0] {
            1
        } else if count <= thresholds[1] {
            2
        } else if count <= thresholds[2] {
            3
        } else {
            4
        };
        days.push(HeatDay {
            date: d.to_string(),
            count,
            level,
            kinds,
        });
        d += Duration::days(1);
    }
    let years: BTreeSet<i32> = by.keys().map(|d| d.year()).collect();
    Ok(Heatmap {
        start: start.to_string(),
        end: end.to_string(),
        thresholds,
        total,
        days,
        years: years.into_iter().collect(),
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct Totals {
    pub quizzes: i64,
    pub tests: i64,
    pub hone_sessions: i64,
    pub questions_answered: i64,
    pub average_percent: Option<f64>,
    pub summaries: i64,
    pub lessons_planned: i64,
    pub activities: i64,
}

pub fn totals(store: &Store, course_id: Option<&str>) -> Result<Totals> {
    let conn = store.conn();
    let count_kind = |kinds: &str| -> Result<i64> {
        Ok(conn.query_row(
            &format!(
                "SELECT count(*) FROM activity WHERE (?1 IS NULL OR course_id = ?1) AND kind IN ({kinds})"
            ),
            params![course_id],
            |r| r.get(0),
        )?)
    };
    let (qa, avg): (i64, Option<f64>) = conn.query_row(
        "SELECT COALESCE(sum(n_questions), 0), avg(percent) FROM attempt WHERE (?1 IS NULL OR course_id = ?1)",
        params![course_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let planned: i64 = conn.query_row(
        "SELECT COALESCE(sum(lessons_complete), 0) FROM course WHERE (?1 IS NULL OR course_id = ?1)",
        params![course_id],
        |r| r.get(0),
    )?;
    Ok(Totals {
        quizzes: count_kind("'quiz'")?,
        tests: count_kind("'test'")?,
        hone_sessions: count_kind("'hone'")?,
        questions_answered: qa,
        average_percent: avg.map(|a| (a * 10.0).round() / 10.0),
        summaries: count_kind("'lesson_summary','summarise','course_summary'")?,
        lessons_planned: planned,
        activities: conn.query_row(
            "SELECT count(*) FROM activity WHERE (?1 IS NULL OR course_id = ?1)",
            params![course_id],
            |r| r.get(0),
        )?,
    })
}

/// Score series per course for the trend chart.
pub fn score_series(store: &Store, course_id: Option<&str>) -> Result<Vec<Value>> {
    let mut st = store.conn().prepare(
        "SELECT t.course_id, a.finished_at, t.kind, t.percent, t.score, t.max_score, t.n_questions, a.scope
         FROM attempt t JOIN activity a ON a.activity_id = t.activity_id WHERE (?1 IS NULL OR t.course_id = ?1) ORDER BY a.finished_at",
    )?;
    let rows = st.query_map(params![course_id], |r| {
        Ok(json!({
            "course_id": r.get::<_, String>(0)?, "at": r.get::<_, String>(1)?, "kind": r.get::<_, String>(2)?,
            "percent": r.get::<_, f64>(3)?, "score": r.get::<_, f64>(4)?, "max_score": r.get::<_, f64>(5)?,
            "n_questions": r.get::<_, i64>(6)?,
            "scope": serde_json::from_str::<Value>(&r.get::<_, String>(7)?).unwrap_or(Value::Null),
        }))
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}
