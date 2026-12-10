//! Recording skill runs (activity) and marked quizzes, tests and hone-skills sessions (attempts).
//!
//! History lives only in the database, never in the memory file. IDs are checked against
//! the indexed course: unknown IDs become stored warnings, not failures, because a quiz
//! may use new questions.

use chrono::{DateTime, Utc};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::analytics::{self, AnalyticsConfig, WeakPoint};
use crate::error::{CoreError, Result};
use crate::fsutil::sha256_hex;
use crate::memory::model::lesson_number;
use crate::store::{parse_ts, ts, Store};

pub const ACTIVITY_KINDS: &[&str] = &[
    "quiz",
    "test",
    "hone",
    "lesson_summary",
    "summarise",
    "course_summary",
    "breakdown",
    "answer",
    "plan_lesson",
    "flashcards_export",
    "dashboard",
    "prep",
    "web_research",
];

pub const ATTEMPT_KINDS: &[&str] = &["quiz", "test", "hone"];

#[derive(Debug, Clone, Deserialize)]
pub struct ActivityInput {
    #[serde(default)]
    pub course_id: Option<String>,
    pub kind: String,
    #[serde(default)]
    pub scope: Vec<String>,
    #[serde(default)]
    pub meta: Value,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub finished_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActivityRecorded {
    pub activity_id: i64,
    pub course_id: Option<String>,
    pub kind: String,
    pub scope: Vec<String>,
    pub warnings: Vec<String>,
}

/// Lesson IDs of a course, from the indexed lesson table.
fn lessons_of(store: &Store, course_id: &str) -> Result<Vec<String>> {
    let mut st = store
        .conn()
        .prepare("SELECT lesson_id FROM lesson WHERE course_id = ?1 ORDER BY number")?;
    let v = st
        .query_map([course_id], |r| r.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(v)
}

/// `5`, `L5`, `lesson 5`, `L05` -> `L05` when the course has that lesson (else the input, upper-cased).
pub fn normalise_lesson(reference: &str, lessons: &[String]) -> String {
    let r = reference.trim();
    let digits: String = r.chars().filter(|c| c.is_ascii_digit()).collect();
    if let Ok(n) = digits.parse::<u32>() {
        if let Some(l) = lessons.iter().find(|l| lesson_number(l) == Some(n)) {
            return l.clone();
        }
        if r.to_uppercase().starts_with('L') || r.chars().all(|c| c.is_ascii_digit()) {
            return format!("L{n:02}");
        }
    }
    r.to_uppercase()
}

/// `O2` + lesson `L05` -> `L05.O2`; `5.O2` or `L5.O2` -> `L05.O2`.
fn normalise_ref(reference: &str, lesson: Option<&str>, lessons: &[String]) -> String {
    let r = reference.trim();
    match r.split_once('.') {
        Some((l, id)) => format!("{}.{}", normalise_lesson(l, lessons), id.trim()),
        None => match lesson {
            Some(l) => format!("{l}.{r}"),
            None => r.to_string(),
        },
    }
}

fn require_known_course(store: &Store, course_id: &str) -> Result<()> {
    let ok = store
        .conn()
        .query_row("SELECT 1 FROM course WHERE course_id = ?1", [course_id], |_| {
            Ok(())
        })
        .optional()?;
    if ok.is_none() {
        return Err(CoreError::not_found(
            format!("no indexed course with id `{course_id}`"),
            "Call course_list for the course IDs, or memory_index on the course's study-time-memory.md first.",
        ));
    }
    Ok(())
}

pub fn record_activity(
    store: &Store,
    input: &ActivityInput,
    session_id: Option<&str>,
    now: DateTime<Utc>,
) -> Result<ActivityRecorded> {
    if !ACTIVITY_KINDS.contains(&input.kind.as_str()) {
        return Err(CoreError::invalid_input(format!(
            "unknown activity kind `{}`; use one of {}",
            input.kind,
            ACTIVITY_KINDS.join(", ")
        )));
    }
    let mut warnings = Vec::new();
    let mut scope = input.scope.clone();
    if let Some(cid) = &input.course_id {
        require_known_course(store, cid)?;
        let lessons = lessons_of(store, cid)?;
        scope = scope.iter().map(|s| normalise_lesson(s, &lessons)).collect();
        for s in &scope {
            if !lessons.contains(s) && s != "COURSE" {
                warnings.push(format!("{s} is not a lesson of {cid}"));
            }
        }
    }
    let finished = input.finished_at.as_deref().and_then(parse_ts).unwrap_or(now);
    let started = input.started_at.as_deref().and_then(parse_ts).unwrap_or(finished);
    let meta = if input.meta.is_null() {
        json!({})
    } else {
        input.meta.clone()
    };
    store.conn().execute(
        "INSERT INTO activity (course_id, kind, scope, started_at, finished_at, meta, session_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![input.course_id, input.kind, serde_json::to_string(&scope)?, ts(started), ts(finished), meta.to_string(), session_id],
    )?;
    Ok(ActivityRecorded {
        activity_id: store.conn().last_insert_rowid(),
        course_id: input.course_id.clone(),
        kind: input.kind.clone(),
        scope,
        warnings,
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AttemptItemInput {
    #[serde(default)]
    pub question_ref: Option<String>,
    #[serde(default)]
    pub question_text: Option<String>,
    #[serde(default)]
    pub lesson_id: Option<String>,
    #[serde(default)]
    pub objectives: Vec<String>,
    #[serde(default)]
    pub level: Option<i64>,
    #[serde(default)]
    pub technique: Option<String>,
    #[serde(default)]
    pub trouble_items: Vec<String>,
    #[serde(default)]
    pub correct: Option<bool>,
    #[serde(default)]
    pub marks_awarded: Option<f64>,
    #[serde(default)]
    pub marks_total: Option<f64>,
    #[serde(default)]
    pub error_type: Option<String>,
    #[serde(default)]
    pub user_answer_excerpt: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AttemptInput {
    pub course_id: String,
    pub kind: String,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub channel: Option<String>,
    pub items: Vec<AttemptItemInput>,
    #[serde(default)]
    pub scope: Vec<String>,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub finished_at: Option<String>,
    #[serde(default)]
    pub meta: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct ObjectiveResult {
    pub objective: String,
    pub questions: usize,
    pub correct: usize,
    pub marks: f64,
    pub max: f64,
    /// secure (all correct), shaky (some wrong), not yet learned (all wrong)
    pub verdict: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WeakPointChanges {
    pub new: Vec<String>,
    pub resolved: Vec<String>,
    pub improved: Vec<String>,
    pub worsened: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AttemptRecorded {
    pub attempt_id: i64,
    pub activity_id: i64,
    pub score: f64,
    pub max_score: f64,
    pub percent: f64,
    pub n_questions: usize,
    pub by_objective: Vec<ObjectiveResult>,
    pub traps_missed: Vec<String>,
    pub weak_points: Vec<WeakPoint>,
    pub changes: WeakPointChanges,
    pub warnings: Vec<String>,
}

fn exists(store: &Store, sql: &str, p: &[&dyn rusqlite::ToSql]) -> Result<bool> {
    Ok(store.conn().query_row(sql, p, |_| Ok(())).optional()?.is_some())
}

pub fn record_attempt(
    store: &Store,
    input: &AttemptInput,
    session_id: Option<&str>,
    now: DateTime<Utc>,
    cfg: &AnalyticsConfig,
) -> Result<AttemptRecorded> {
    let cid = input.course_id.as_str();
    require_known_course(store, cid)?;
    if !ATTEMPT_KINDS.contains(&input.kind.as_str()) {
        return Err(CoreError::invalid_input(format!(
            "attempt kind must be quiz, test or hone, not `{}`",
            input.kind
        )));
    }
    if input.items.is_empty() {
        return Err(CoreError::invalid_input("an attempt needs at least one item"));
    }
    let lessons = lessons_of(store, cid)?;
    let before = analytics::weak_points(store, Some(cid), &[], 50, now, cfg)?;

    let finished = input.finished_at.as_deref().and_then(parse_ts).unwrap_or(now);
    let mut warnings: Vec<String> = Vec::new();

    struct Norm {
        question_ref: String,
        lesson: Option<String>,
        objectives: Vec<String>,
        trouble: Vec<String>,
        awarded: f64,
        total: f64,
        correct: bool,
        src: AttemptItemInput,
    }
    // Bare IDs such as `O2` or `X1` belong to the attempt's one lesson when that is clear:
    // from a one-lesson scope, or from the lessons the other items name.
    let default_lesson: Option<String> = {
        let scoped: Vec<String> = input
            .scope
            .iter()
            .map(|s| normalise_lesson(s, &lessons))
            .collect();
        if scoped.len() == 1 {
            Some(scoped[0].clone())
        } else {
            let mut named: Vec<String> = Vec::new();
            for it in &input.items {
                let mut cands: Vec<String> = it
                    .lesson_id
                    .iter()
                    .map(|l| normalise_lesson(l, &lessons))
                    .collect();
                for r in it
                    .question_ref
                    .iter()
                    .chain(it.objectives.iter())
                    .chain(it.trouble_items.iter())
                {
                    if let Some((l, _)) = r.split_once('.') {
                        if !r.starts_with("new:") {
                            cands.push(normalise_lesson(l, &lessons));
                        }
                    }
                }
                for c in cands {
                    if !named.contains(&c) {
                        named.push(c);
                    }
                }
            }
            (named.len() == 1).then(|| named[0].clone())
        }
    };
    let mut norm = Vec::new();
    for (i, it) in input.items.iter().enumerate() {
        let pos = i + 1;
        let explicit = it.lesson_id.as_deref().map(|l| normalise_lesson(l, &lessons));
        let from_ref = it
            .question_ref
            .iter()
            .chain(it.objectives.iter())
            .filter(|r| !r.starts_with("new:"))
            .find_map(|r| r.split_once('.').map(|(l, _)| normalise_lesson(l, &lessons)));
        let mut lesson = explicit.or(from_ref).or_else(|| default_lesson.clone());
        let qref = match &it.question_ref {
            Some(q) if !q.trim().is_empty() && !q.starts_with("new:") => {
                let r = normalise_ref(q, lesson.as_deref(), &lessons);
                if let Some((l, qid)) = r.split_once('.') {
                    lesson.get_or_insert_with(|| l.to_string());
                    if !exists(
                        store,
                        "SELECT 1 FROM question WHERE course_id = ?1 AND lesson_id = ?2 AND question_id = ?3",
                        &[&cid, &l, &qid],
                    )? {
                        warnings.push(format!("Q{pos}: {r} is not in the question bank"));
                    }
                }
                r
            }
            Some(q) if q.starts_with("new:") => q.clone(),
            _ => format!(
                "new:{}",
                &sha256_hex(
                    it.question_text
                        .as_deref()
                        .unwrap_or(&format!("{pos}"))
                        .as_bytes()
                )[..10]
            ),
        };
        let mut objectives: Vec<String> = it
            .objectives
            .iter()
            .map(|o| normalise_ref(o, lesson.as_deref(), &lessons))
            .collect();
        objectives.dedup();
        if lesson.is_none() {
            lesson = objectives
                .first()
                .and_then(|o| o.split_once('.'))
                .map(|(l, _)| l.to_string());
        }
        for o in &objectives {
            match o.split_once('.') {
                Some((l, oid)) => {
                    let found = exists(store, "SELECT 1 FROM objective WHERE course_id = ?1 AND lesson_id = ?2 AND objective_id = ?3", &[&cid, &l, &oid])?;
                    if !found {
                        warnings.push(format!("Q{pos}: objective {o} is not in the course"));
                    }
                }
                None => warnings.push(format!("Q{pos}: objective {o} has no lesson")),
            }
        }
        let trouble: Vec<String> = it
            .trouble_items
            .iter()
            .map(|t| normalise_ref(t, lesson.as_deref(), &lessons))
            .collect();
        for t in &trouble {
            if let Some((l, tid)) = t.split_once('.') {
                if !exists(
                    store,
                    "SELECT 1 FROM item WHERE course_id = ?1 AND lesson_id = ?2 AND item_id = ?3",
                    &[&cid, &l, &tid],
                )? {
                    warnings.push(format!("Q{pos}: item {t} is not in the course"));
                }
            }
        }
        if let Some(l) = &lesson {
            if !lessons.contains(l) {
                warnings.push(format!("Q{pos}: {l} is not a lesson of {cid}"));
            }
        }
        let total = it.marks_total.filter(|t| *t > 0.0).unwrap_or(1.0);
        let awarded = match (it.marks_awarded, it.correct) {
            (Some(a), _) => a.clamp(0.0, total),
            (None, Some(true)) => total,
            (None, _) => 0.0,
        };
        if it.marks_awarded.is_none() && it.correct.is_none() {
            warnings.push(format!("Q{pos}: no result given; counted as 0"));
        }
        let correct = it.correct.unwrap_or(awarded / total >= 0.5);
        norm.push(Norm {
            question_ref: qref,
            lesson,
            objectives,
            trouble,
            awarded,
            total,
            correct,
            src: it.clone(),
        });
    }

    let score: f64 = norm.iter().map(|n| n.awarded).sum();
    let max: f64 = norm.iter().map(|n| n.total).sum();
    let percent = if max > 0.0 {
        (score / max * 1000.0).round() / 10.0
    } else {
        0.0
    };

    let tx = store.conn().unchecked_transaction()?;
    let mut scope: Vec<String> = input
        .scope
        .iter()
        .map(|s| normalise_lesson(s, &lessons))
        .collect();
    if scope.is_empty() {
        for n in &norm {
            if let Some(l) = &n.lesson {
                if !scope.contains(l) {
                    scope.push(l.clone());
                }
            }
        }
    }
    let started = input.started_at.as_deref().and_then(parse_ts).unwrap_or(finished);
    let mut meta = if input.meta.is_null() {
        json!({})
    } else {
        input.meta.clone()
    };
    if let Some(m) = meta.as_object_mut() {
        m.insert("score".into(), json!(score));
        m.insert("max_score".into(), json!(max));
    }
    tx.execute(
        "INSERT INTO activity (course_id, kind, scope, started_at, finished_at, meta, session_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![cid, input.kind, serde_json::to_string(&scope)?, ts(started), ts(finished), meta.to_string(), session_id],
    )?;
    let activity_id = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO attempt (activity_id, course_id, kind, format, n_questions, score, max_score, percent, channel, warnings)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            activity_id, cid, input.kind, input.format.as_deref().map(str::to_uppercase), norm.len() as i64, score, max, percent,
            input.channel, serde_json::to_string(&warnings)?
        ],
    )?;
    let attempt_id = tx.last_insert_rowid();
    for (i, n) in norm.iter().enumerate() {
        let excerpt = n
            .src
            .user_answer_excerpt
            .as_ref()
            .map(|s| s.chars().take(280).collect::<String>());
        tx.execute(
            "INSERT INTO attempt_item (attempt_id, position, question_ref, question_text, lesson_id, objectives, level, technique,
                trouble_items, correct, marks_awarded, marks_total, error_type, user_answer_excerpt, answered_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                attempt_id,
                (i + 1) as i64,
                n.question_ref,
                n.src.question_text,
                n.lesson,
                serde_json::to_string(&n.objectives)?,
                n.src.level,
                n.src.technique,
                serde_json::to_string(&n.trouble)?,
                n.correct as i64,
                n.awarded,
                n.total,
                n.src.error_type,
                excerpt,
                ts(finished),
            ],
        )?;
        let result = n.awarded / n.total;
        for target in n.objectives.iter().chain(n.trouble.iter()) {
            analytics::update_review(&tx, cid, target, result, finished)?;
        }
    }
    tx.commit()?;
    analytics::refresh_mastery(store, cid, now, cfg)?;

    // Per-objective results for this attempt.
    let mut by: Vec<ObjectiveResult> = Vec::new();
    for n in &norm {
        for o in &n.objectives {
            let e = match by.iter_mut().position(|x| &x.objective == o) {
                Some(i) => &mut by[i],
                None => {
                    by.push(ObjectiveResult {
                        objective: o.clone(),
                        questions: 0,
                        correct: 0,
                        marks: 0.0,
                        max: 0.0,
                        verdict: String::new(),
                    });
                    by.last_mut().unwrap()
                }
            };
            e.questions += 1;
            e.correct += n.correct as usize;
            e.marks += n.awarded;
            e.max += n.total;
        }
    }
    for e in &mut by {
        e.verdict = if e.correct == e.questions {
            "secure"
        } else if e.correct == 0 {
            "not yet learned"
        } else {
            "shaky"
        }
        .into();
    }
    let mut traps: Vec<String> = norm
        .iter()
        .filter(|n| !n.correct)
        .flat_map(|n| n.trouble.clone())
        .collect();
    traps.sort();
    traps.dedup();

    let after = analytics::weak_points(store, Some(cid), &[], 50, now, cfg)?;
    let changes = diff_weak(&before, &after);
    let weak_points: Vec<WeakPoint> = after.into_iter().take(5).collect();
    Ok(AttemptRecorded {
        attempt_id,
        activity_id,
        score,
        max_score: max,
        percent,
        n_questions: norm.len(),
        by_objective: by,
        traps_missed: traps,
        weak_points,
        changes,
        warnings,
    })
}

fn diff_weak(before: &[WeakPoint], after: &[WeakPoint]) -> WeakPointChanges {
    let find = |v: &[WeakPoint], r: &str| v.iter().find(|w| w.target_ref == r).cloned();
    let mut c = WeakPointChanges {
        new: vec![],
        resolved: vec![],
        improved: vec![],
        worsened: vec![],
    };
    for a in after {
        match find(before, &a.target_ref) {
            None => c.new.push(a.target_ref.clone()),
            Some(b) => match (b.mastery, a.mastery) {
                (Some(x), Some(y)) if y > x + 0.001 => c.improved.push(a.target_ref.clone()),
                (Some(x), Some(y)) if y < x - 0.001 => c.worsened.push(a.target_ref.clone()),
                _ => {}
            },
        }
    }
    for b in before {
        if find(after, &b.target_ref).is_none() {
            c.resolved.push(b.target_ref.clone());
        }
    }
    c
}

#[derive(Debug, Clone, Serialize)]
pub struct HistoryRow {
    pub activity_id: i64,
    pub course_id: Option<String>,
    pub course_title: Option<String>,
    pub kind: String,
    pub scope: Value,
    pub started_at: String,
    pub finished_at: String,
    pub meta: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempt: Option<Value>,
}

pub fn history(
    store: &Store,
    course_id: Option<&str>,
    kind: Option<&str>,
    since: Option<&str>,
    limit: usize,
) -> Result<Vec<HistoryRow>> {
    let mut st = store.conn().prepare(
        "SELECT a.activity_id, a.course_id, c.title, a.kind, a.scope, a.started_at, a.finished_at, a.meta,
                t.attempt_id, t.format, t.n_questions, t.score, t.max_score, t.percent, t.channel
         FROM activity a LEFT JOIN course c ON c.course_id = a.course_id LEFT JOIN attempt t ON t.activity_id = a.activity_id
         WHERE (?1 IS NULL OR a.course_id = ?1) AND (?2 IS NULL OR a.kind = ?2) AND (?3 IS NULL OR a.finished_at >= ?3)
         ORDER BY a.finished_at DESC, a.activity_id DESC LIMIT ?4",
    )?;
    let rows = st.query_map(params![course_id, kind, since, limit as i64], |r| {
        let attempt_id: Option<i64> = r.get(8)?;
        let attempt = match attempt_id {
            Some(id) => Some(json!({
                "attempt_id": id, "format": r.get::<_, Option<String>>(9)?, "n_questions": r.get::<_, i64>(10)?,
                "score": r.get::<_, f64>(11)?, "max_score": r.get::<_, f64>(12)?, "percent": r.get::<_, f64>(13)?,
                "channel": r.get::<_, Option<String>>(14)?,
            })),
            None => None,
        };
        Ok(HistoryRow {
            activity_id: r.get(0)?,
            course_id: r.get(1)?,
            course_title: r.get(2)?,
            kind: r.get(3)?,
            scope: serde_json::from_str(&r.get::<_, String>(4)?).unwrap_or(Value::Null),
            started_at: r.get(5)?,
            finished_at: r.get(6)?,
            meta: serde_json::from_str(&r.get::<_, String>(7)?).unwrap_or(Value::Null),
            attempt,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}
