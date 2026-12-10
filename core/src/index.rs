//! Copy a validated memory file into the content tables and the full-text index.
//!
//! * Unchanged files are skipped by `memory_hash`.
//! * Inside a changed file only the blocks whose text changed are re-indexed.
//! * One course's content is replaced in a single transaction; history tables are never touched.

use std::collections::BTreeMap;
use std::path::Path;

use chrono::{DateTime, Utc};
use rusqlite::{params, OptionalExtension, Transaction};
use serde::Serialize;

use crate::error::{CoreError, Result};
use crate::fsutil;
use crate::memory::model::{
    block_kind, classify_lesson_key, lesson_number, split_value, BlockKind, CourseView, LessonKey,
    LessonView, Memory,
};
use crate::memory::organise::organise_file;
use crate::memory::parse::{parse, RawBlock};
use crate::memory::validate::{validate, Report};
use crate::store::{ts, Store};
use crate::util::slug;

#[derive(Debug, Clone)]
pub struct IndexOptions {
    /// Organise the file (with a backup) before indexing.
    pub organise: bool,
    pub keep_backups: usize,
    /// Re-index even when the file hash is unchanged.
    pub force: bool,
    pub now: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonStatus {
    pub lesson_id: String,
    pub title: String,
    pub status: String,
    pub rev: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct IndexOutcome {
    pub course_id: String,
    pub title: String,
    pub memory_path: String,
    pub skipped: bool,
    pub organised: bool,
    pub backup: Option<String>,
    pub memory_status: String,
    pub blocks_reindexed: Vec<String>,
    pub blocks_removed: Vec<String>,
    pub lessons: Vec<LessonStatus>,
    pub errors: usize,
    pub warnings: usize,
    /// The checker's issues (only filled when there are any).
    pub issues: Vec<crate::memory::validate::Issue>,
}

/// The part name used by `memory_line` for a key, for token-efficient reads.
pub fn part_of(block: &str, key: &str) -> (String, Option<String>) {
    if block == "COURSE" {
        let part = if key.starts_with("course.objective.") {
            "objectives"
        } else if key.starts_with("course.assessment.") {
            "assessment"
        } else if key.starts_with("resource.") {
            "resources"
        } else if key.starts_with("lesson.index.") {
            "index"
        } else if key.starts_with("course.difficulty.top.") {
            "difficulties"
        } else if key.starts_with("course.gap.open.") {
            "gaps"
        } else if key.starts_with("course.reference.") {
            "references"
        } else {
            "course"
        };
        let id = key
            .rsplit_once('.')
            .map(|(_, id)| id.to_string())
            .filter(|_| part != "course");
        return (part.to_string(), id);
    }
    match classify_lesson_key(block, key) {
        Some(LessonKey::Item { group, id }) => {
            let part = match group.as_str() {
                "objective" => "objectives",
                "concept" => "concepts",
                "definition" => "definitions",
                "formula" => "formulas",
                "method" => "methods",
                "example" => "examples",
                "question" => "questions",
                "gap" => "gaps",
                "supplement" => "supplements",
                "reference" => "references",
                other => other, // emphasis, difficult, tricky, forgettable
            };
            (part.to_string(), Some(id))
        }
        Some(LessonKey::Scalar(name)) => {
            let scores = name.starts_with("score.")
                || name.starts_with("verdict.") && name != "verdict.final"
                || name.starts_with("research.");
            ((if scores { "scores" } else { "meta" }).to_string(), None)
        }
        None => ("meta".into(), None),
    }
}

fn course_id_for(store: &Store, abs: &str, course: Option<&CourseView>) -> Result<String> {
    let conn = store.conn();
    if let Some(id) = conn
        .query_row(
            "SELECT course_id FROM course WHERE memory_path = ?1",
            [abs],
            |r| r.get::<_, String>(0),
        )
        .optional()?
    {
        return Ok(id);
    }
    let usable = |s: Option<&str>| {
        s.map(str::trim)
            .filter(|s| !s.is_empty() && *s != "not stated" && *s != "none")
            .map(String::from)
    };
    let base = course
        .and_then(|c| usable(c.scalar("course.code")).or_else(|| usable(c.scalar("course.title"))))
        .map(|s| slug(&s))
        .unwrap_or_else(|| "course".into());
    let taken: bool = conn
        .query_row("SELECT 1 FROM course WHERE course_id = ?1", [&base], |_| Ok(()))
        .optional()?
        .is_some();
    if !taken {
        return Ok(base);
    }
    Ok(format!("{base}-{}", &fsutil::sha256_hex(abs.as_bytes())[..6]))
}

/// Index a memory file. Damaged files are refused (and the course, if known, is marked DAMAGED).
pub fn index_file(store: &Store, path: &Path, opts: &IndexOptions) -> Result<IndexOutcome> {
    let abs = fsutil::abs_path(path);
    let abs_s = abs.to_string_lossy().into_owned();
    let mut organised = false;
    let mut backup = None;
    if opts.organise {
        match organise_file(&abs, opts.keep_backups) {
            Ok(r) => {
                organised = r.changed;
                backup = r.backup.map(|p| p.to_string_lossy().into_owned());
            }
            Err(e) => {
                mark_damaged(store, &abs_s)?;
                return Err(e);
            }
        }
    }
    let text = fsutil::read_text(&abs)?;
    let mut out = index_text(store, &abs_s, &text, opts).inspect_err(|e| {
        if e.code == "MEMORY_DAMAGED" {
            let _ = mark_damaged(store, &abs_s);
        }
    })?;
    out.organised = organised;
    out.backup = backup;
    Ok(out)
}

fn mark_damaged(store: &Store, abs: &str) -> Result<()> {
    store.conn().execute(
        "UPDATE course SET memory_status = 'DAMAGED', memory_hash = NULL WHERE memory_path = ?1",
        [abs],
    )?;
    Ok(())
}

/// Index memory text that lives at `abs_path` (the path is the course's identity).
pub fn index_text(store: &Store, abs_path: &str, text: &str, opts: &IndexOptions) -> Result<IndexOutcome> {
    let hash = fsutil::sha256_hex(text.as_bytes());
    let parsed = parse(text);
    let report = validate(&parsed);
    if report.structural {
        return Err(CoreError::new(
            "MEMORY_DAMAGED",
            "the memory file is damaged (a block is half-written or duplicated), so it was not indexed",
            "Run study-planner to rewrite the damaged block in full, or restore a copy from .study-time/backups.",
        )
        .with_details(serde_json::to_value(&report).unwrap_or_default()));
    }
    let memory = Memory::from_parsed(&parsed);
    let course_id = course_id_for(store, abs_path, memory.course.as_ref())?;

    let existing_hash: Option<Option<String>> = store
        .conn()
        .query_row(
            "SELECT memory_hash FROM course WHERE course_id = ?1",
            [&course_id],
            |r| r.get(0),
        )
        .optional()?;
    if !opts.force && existing_hash.flatten().as_deref() == Some(hash.as_str()) {
        return outcome(store, &course_id, abs_path, true, &report, vec![], vec![]);
    }

    let tx = store.conn().unchecked_transaction()?;
    let now = ts(opts.now);
    upsert_course(&tx, &course_id, abs_path, &hash, &memory, &report, &now)?;

    // Keep every REV for audit.
    for b in &parsed.blocks {
        if let Some(rev) = b.rev {
            let t = b.to_text();
            tx.execute(
                "INSERT OR IGNORE INTO memory_block (course_id, block, rev, raw_text, block_hash, indexed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![course_id, b.name, rev, t, fsutil::sha256_hex(t.as_bytes()), now],
            )?;
        }
    }

    let mut state: BTreeMap<String, String> = BTreeMap::new();
    {
        let mut st = tx.prepare("SELECT block, block_hash FROM block_state WHERE course_id = ?1")?;
        let rows = st.query_map([&course_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (b, h) = row?;
            state.insert(b, h);
        }
    }
    let mut reindexed = Vec::new();
    for b in &memory.blocks {
        let h = fsutil::sha256_hex(b.to_text().as_bytes());
        if !opts.force && state.get(&b.name) == Some(&h) {
            continue;
        }
        clear_block(&tx, &course_id, &b.name)?;
        insert_block(&tx, &course_id, b)?;
        tx.execute(
            "INSERT OR REPLACE INTO block_state (course_id, block, rev, block_hash) VALUES (?1, ?2, ?3, ?4)",
            params![course_id, b.name, b.rev.unwrap_or(0), h],
        )?;
        reindexed.push(b.name.clone());
    }
    let mut removed = Vec::new();
    for name in state.keys() {
        if memory.block(name).is_none() {
            clear_block(&tx, &course_id, name)?;
            tx.execute(
                "DELETE FROM block_state WHERE course_id = ?1 AND block = ?2",
                params![course_id, name],
            )?;
            removed.push(name.clone());
        }
    }
    rebuild_lessons(&tx, &course_id, &memory)?;
    tx.commit()?;
    outcome(store, &course_id, abs_path, false, &report, reindexed, removed)
}

fn upsert_course(
    tx: &Transaction,
    course_id: &str,
    abs: &str,
    hash: &str,
    m: &Memory,
    report: &Report,
    now: &str,
) -> Result<()> {
    let c = m.course.as_ref();
    let get = |k: &str| c.and_then(|c| c.scalar(k)).map(String::from);
    let status = if report.errors > 0 {
        "ERRORS"
    } else if report.warnings > 0 {
        "WARNINGS"
    } else {
        "OK"
    };
    let total = c.map(|c| c.index.len()).unwrap_or(m.lessons.len());
    let complete = c
        .map(|c| {
            c.index
                .iter()
                .filter(|e| e.field("status") == Some("COMPLETE"))
                .count()
        })
        .unwrap_or_else(|| m.lessons.iter().filter(|l| l.status() == "COMPLETE").count());
    tx.execute(
        "INSERT INTO course (course_id, title, code, level, institution, memory_path, memory_hash, memory_status,
            memory_progress, last_indexed_at, last_updated, schema_version, course_rev, lessons_total, lessons_complete, errors, warnings)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)
         ON CONFLICT(course_id) DO UPDATE SET title=excluded.title, code=excluded.code, level=excluded.level,
            institution=excluded.institution, memory_path=excluded.memory_path, memory_hash=excluded.memory_hash,
            memory_status=excluded.memory_status, memory_progress=excluded.memory_progress,
            last_indexed_at=excluded.last_indexed_at, last_updated=excluded.last_updated,
            schema_version=excluded.schema_version, course_rev=excluded.course_rev,
            lessons_total=excluded.lessons_total, lessons_complete=excluded.lessons_complete,
            errors=excluded.errors, warnings=excluded.warnings",
        params![
            course_id,
            get("course.title").unwrap_or_else(|| "Untitled course".into()),
            get("course.code"),
            get("course.level"),
            get("course.institution"),
            abs,
            hash,
            status,
            get("memory.status"),
            now,
            get("memory.last.update"),
            get("memory.schema"),
            c.map(|c| c.rev),
            total as i64,
            complete as i64,
            report.errors as i64,
            report.warnings as i64,
        ],
    )?;
    Ok(())
}

fn clear_block(tx: &Transaction, course_id: &str, block: &str) -> Result<()> {
    for table in ["objective", "item", "question", "gap"] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE course_id = ?1 AND lesson_id = ?2"),
            params![course_id, block],
        )?;
    }
    if block == "COURSE" {
        tx.execute("DELETE FROM resource WHERE course_id = ?1", [course_id])?;
    }
    tx.execute(
        "DELETE FROM memory_line WHERE course_id = ?1 AND block = ?2",
        params![course_id, block],
    )?;
    tx.execute(
        "DELETE FROM content_fts WHERE course_id = ?1 AND lesson_id = ?2",
        params![course_id, block],
    )?;
    Ok(())
}

fn fts(tx: &Transaction, course: &str, lesson: &str, item: &str, kind: &str, text: &str) -> Result<()> {
    tx.execute(
        "INSERT INTO content_fts (course_id, lesson_id, item_id, kind, text) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![course, lesson, item, kind, text],
    )?;
    Ok(())
}

fn level(s: Option<&str>) -> Option<i64> {
    s.and_then(|x| x.trim().parse().ok())
}

fn insert_block(tx: &Transaction, course_id: &str, b: &RawBlock) -> Result<()> {
    for (seq, l) in b.lines.iter().enumerate() {
        let (part, item) = part_of(&b.name, &l.key);
        tx.execute(
            "INSERT INTO memory_line (course_id, block, seq, key, value, part, item_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![course_id, b.name, seq as i64, l.key, l.value, part, item],
        )?;
    }
    match block_kind(&b.name) {
        BlockKind::Course => {
            let c = CourseView::from_block(b);
            for (id, sv, _) in &c.resources {
                tx.execute(
                    "INSERT OR REPLACE INTO resource (course_id, resource_id, file, type, covers, read_status) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![course_id, id, sv.field("file"), sv.field("type"), sv.field("covers"), sv.field("read")],
                )?;
            }
            for (id, v, _) in c.list("course.objective") {
                let sv = split_value(v, false);
                tx.execute(
                    "INSERT OR REPLACE INTO objective (course_id, lesson_id, objective_id, text, level) VALUES (?1, 'COURSE', ?2, ?3, ?4)",
                    params![course_id, id, sv.head_text(), level(sv.field("level"))],
                )?;
                fts(tx, course_id, "COURSE", id, "objective", &sv.head_text())?;
            }
            for (id, v, _) in c.list("course.gap.open") {
                if v.trim() != "none" {
                    tx.execute(
                        "INSERT OR REPLACE INTO gap (course_id, lesson_id, gap_id, text, status, closed_by) VALUES (?1, 'COURSE', ?2, ?3, 'OPEN', NULL)",
                        params![course_id, format!("open.{id}"), v],
                    )?;
                }
            }
        }
        BlockKind::Lesson(_) => {
            let Some(l) = LessonView::from_block(b) else {
                return Ok(());
            };
            for it in &l.items {
                let lid = l.id.as_str();
                match it.group.as_str() {
                    "objective" => {
                        tx.execute(
                            "INSERT OR REPLACE INTO objective (course_id, lesson_id, objective_id, text, level) VALUES (?1, ?2, ?3, ?4, ?5)",
                            params![course_id, lid, it.id, it.split.head_text(), level(it.field("level"))],
                        )?;
                        fts(tx, course_id, lid, &it.id, "objective", &it.split.head_text())?;
                    }
                    "question" => {
                        tx.execute(
                            "INSERT OR REPLACE INTO question (course_id, lesson_id, question_id, origin, text, type, marks, level, objectives, needs, answer)
                             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                            params![
                                course_id, lid, it.id, it.origin(), it.split.head_text(), it.field("type"), it.field("marks"),
                                level(it.field("level")), it.field("objectives"), it.field("needs"), it.field("answer")
                            ],
                        )?;
                        let t = format!("{} {}", it.split.head_text(), it.field("answer").unwrap_or(""));
                        fts(tx, course_id, lid, &it.id, "question", &t)?;
                    }
                    "gap" => {
                        let status = it.field("status").unwrap_or("OPEN");
                        let (st, by) = match status.split_once(" by ") {
                            Some((s, by)) => (s.trim().to_string(), Some(by.trim().to_string())),
                            None => (status.trim().to_string(), None),
                        };
                        tx.execute(
                            "INSERT OR REPLACE INTO gap (course_id, lesson_id, gap_id, text, status, closed_by) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                            params![course_id, lid, it.id, it.split.head_text(), st, by],
                        )?;
                    }
                    kind => {
                        let source = it.field("source").or(it.field("evidence")).or(it.field("url"));
                        tx.execute(
                            "INSERT OR REPLACE INTO item (course_id, lesson_id, item_id, kind, title, body, source) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                            params![course_id, lid, it.id, kind, it.title(), it.body(), source],
                        )?;
                        if kind != "reference" {
                            let mut t = it.split.head_text();
                            for f in ["fix", "avoid", "hook", "use when", "signal"] {
                                if let Some(v) = it.field(f) {
                                    t.push(' ');
                                    t.push_str(v);
                                }
                            }
                            fts(tx, course_id, lid, &it.id, kind, &t)?;
                        }
                    }
                }
            }
            fts(tx, course_id, &l.id, "title", "title", l.title())?;
        }
        BlockKind::Unknown => {}
    }
    Ok(())
}

/// The lesson table merges the course's lesson index with each lesson block.
fn rebuild_lessons(tx: &Transaction, course_id: &str, m: &Memory) -> Result<()> {
    tx.execute("DELETE FROM lesson WHERE course_id = ?1", [course_id])?;
    let mut ids: Vec<String> = m
        .course
        .as_ref()
        .map(|c| c.index.iter().map(|e| e.lesson_id.clone()).collect())
        .unwrap_or_default();
    for l in &m.lessons {
        if !ids.contains(&l.id) {
            ids.push(l.id.clone());
        }
    }
    for id in ids {
        let Some(number) = lesson_number(&id) else {
            continue;
        };
        let entry = m.course.as_ref().and_then(|c| c.index_entry(&id));
        let block = m.lesson(&id);
        let pick = |block_key: &str, index_key: &str| -> Option<String> {
            block
                .and_then(|b| b.scalar(block_key).map(String::from))
                .or_else(|| entry.and_then(|e| e.field(index_key).map(String::from)))
        };
        let (priority, reason) = match block.and_then(|b| b.scalar("study.priority")) {
            Some(p) => match p.split_once(" :: ") {
                Some((a, b)) => (Some(a.trim().to_string()), Some(b.trim().to_string())),
                None => (Some(p.trim().to_string()), None),
            },
            None => (entry.and_then(|e| e.field("priority").map(String::from)), None),
        };
        let bank = block
            .map(|b| b.question_count() as i64)
            .or_else(|| entry.and_then(|e| e.bank()).map(i64::from))
            .unwrap_or(0);
        tx.execute(
            "INSERT INTO lesson (course_id, lesson_id, number, title, status, rev, verdict_note, verdict_balance, verdict_bank,
                verdict_final, research_tier, bank_size, priority, priority_reason, time_weight, target_depth)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                course_id,
                id,
                number,
                pick("title", "title"),
                entry.and_then(|e| e.field("status").map(String::from)).or_else(|| block.map(|b| b.status().to_string())),
                block.map(|b| b.rev as i64).unwrap_or(0),
                pick("verdict.note", "note"),
                block.and_then(|b| b.scalar("verdict.balance")),
                block.and_then(|b| b.scalar("verdict.bank")),
                pick("verdict.final", "final"),
                pick("research.tier", "tier"),
                bank,
                priority,
                reason,
                block.and_then(|b| b.scalar("study.time.weight")).and_then(|w| w.trim().parse::<f64>().ok()),
                block.and_then(|b| b.scalar("target.depth")).and_then(|d| d.trim().parse::<i64>().ok()),
            ],
        )?;
    }
    Ok(())
}

fn outcome(
    store: &Store,
    course_id: &str,
    abs: &str,
    skipped: bool,
    report: &Report,
    reindexed: Vec<String>,
    removed: Vec<String>,
) -> Result<IndexOutcome> {
    let conn = store.conn();
    let (title, status): (String, String) = conn.query_row(
        "SELECT title, memory_status FROM course WHERE course_id = ?1",
        [course_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let mut st = conn.prepare("SELECT lesson_id, COALESCE(title, ''), COALESCE(status, ''), rev FROM lesson WHERE course_id = ?1 ORDER BY number")?;
    let lessons = st
        .query_map([course_id], |r| {
            Ok(LessonStatus {
                lesson_id: r.get(0)?,
                title: r.get(1)?,
                status: r.get(2)?,
                rev: r.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(IndexOutcome {
        course_id: course_id.to_string(),
        title,
        memory_path: abs.to_string(),
        skipped,
        organised: false,
        backup: None,
        memory_status: status,
        blocks_reindexed: reindexed,
        blocks_removed: removed,
        lessons,
        errors: report.errors,
        warnings: report.warnings,
        issues: report.issues.clone(),
    })
}
