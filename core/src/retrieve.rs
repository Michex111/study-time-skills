//! Token-efficient reads of indexed memory.
//!
//! Every Study Time skill used to read the whole memory file. These reads return only
//! what a step needs:
//!
//! * **scope**: the course block, named lessons, or single items (`L05.T1`);
//! * **parts**: e.g. a lesson's objectives, question bank and traps, or a preset per skill;
//! * **omit_fields / brief**: drop fields such as URLs, or keep only item titles;
//! * **max_tokens / offset**: a budget with a cursor to continue;
//! * **delta**: content this chat has already received is not sent again.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::fsutil::sha256_hex;
use crate::memory::model::lesson_number;
use crate::session;
use crate::store::Store;
use crate::util::estimate_tokens;

/// A memory line: key, value, part, item ID.
type LineRow = (String, String, String, Option<String>);

pub const COURSE_PARTS: &[&str] = &[
    "course",
    "objectives",
    "assessment",
    "resources",
    "index",
    "difficulties",
    "gaps",
    "references",
];
pub const LESSON_PARTS: &[&str] = &[
    "meta",
    "objectives",
    "concepts",
    "definitions",
    "formulas",
    "methods",
    "examples",
    "emphasis",
    "difficult",
    "tricky",
    "forgettable",
    "questions",
    "gaps",
    "supplements",
    "references",
    "scores",
];

/// Presets: (course parts, lesson parts, default scope is course only).
pub fn preset(name: &str) -> Option<(Vec<&'static str>, Vec<&'static str>, bool)> {
    let p = match name {
        "outline" => (vec!["course", "index", "difficulties", "gaps"], vec![], true),
        "gate" => (vec!["course", "index", "resources"], vec![], true),
        "quiz" => (
            vec![],
            vec![
                "meta",
                "objectives",
                "definitions",
                "formulas",
                "methods",
                "emphasis",
                "trouble",
                "questions",
            ],
            false,
        ),
        "test" => (
            vec!["course", "assessment", "index"],
            vec![
                "meta",
                "objectives",
                "formulas",
                "methods",
                "trouble",
                "questions",
            ],
            false,
        ),
        "hone" => (
            vec!["assessment"],
            vec![
                "meta",
                "objectives",
                "formulas",
                "methods",
                "trouble",
                "questions",
            ],
            false,
        ),
        "summary" => (
            vec!["course"],
            vec![
                "meta",
                "objectives",
                "content",
                "trouble",
                "questions",
                "gaps",
                "supplements",
            ],
            false,
        ),
        "course-summary" => (
            vec!["course", "objectives", "difficulties", "gaps"],
            vec!["all"],
            false,
        ),
        "breakdown" => (
            vec!["course", "objectives", "assessment", "index", "resources"],
            vec![
                "meta",
                "objectives",
                "concepts",
                "emphasis",
                "trouble",
                "questions",
            ],
            false,
        ),
        "answer" => (
            vec!["course"],
            vec![
                "meta",
                "objectives",
                "content",
                "trouble",
                "questions",
                "supplements",
                "references",
            ],
            false,
        ),
        "flashcards" => (
            vec![],
            vec!["meta", "formulas", "tricky", "forgettable", "questions"],
            false,
        ),
        "planner" => (vec!["all"], vec!["all"], false),
        _ => return None,
    };
    Some(p)
}

pub const PRESETS: &[&str] = &[
    "outline",
    "gate",
    "quiz",
    "test",
    "hone",
    "summary",
    "course-summary",
    "breakdown",
    "answer",
    "flashcards",
    "planner",
];

fn expand_lesson_part(p: &str) -> Vec<String> {
    match p {
        "trouble" => vec!["difficult".into(), "tricky".into(), "forgettable".into()],
        "content" => [
            "concepts",
            "definitions",
            "formulas",
            "methods",
            "examples",
            "emphasis",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect(),
        "bank" => vec!["questions".into()],
        "all" => LESSON_PARTS.iter().map(|s| s.to_string()).collect(),
        other => vec![other.to_string()],
    }
}

fn expand_course_part(p: &str) -> Vec<String> {
    match p {
        "all" => COURSE_PARTS.iter().map(|s| s.to_string()).collect(),
        other => vec![other.to_string()],
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct GetRequest {
    pub course_id: String,
    #[serde(default)]
    pub scope: Vec<String>,
    #[serde(default)]
    pub parts: Vec<String>,
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default)]
    pub omit_fields: Vec<String>,
    #[serde(default)]
    pub brief: bool,
    #[serde(default)]
    pub max_tokens: Option<usize>,
    #[serde(default)]
    pub offset: usize,
    #[serde(default)]
    pub refresh: bool,
    #[serde(default)]
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GetResponse {
    pub course_id: String,
    pub text: String,
    pub blocks: Vec<(String, i64)>,
    /// Parts not sent because this chat already received exactly this content.
    pub unchanged: Vec<String>,
    /// Lessons in scope that are not planned yet (no block).
    pub pending_lessons: Vec<String>,
    /// Scope entries that match nothing.
    pub missing: Vec<String>,
    pub tokens_est: usize,
    pub tokens_saved: usize,
    pub truncated: bool,
    pub next_offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

struct Section {
    block: String,
    rev: i64,
    part: String,
    lines: Vec<(String, String)>,
}

/// Fail early when the course is unknown or its memory is damaged.
pub fn require_course(store: &Store, course_id: &str) -> Result<(String, String)> {
    let row: Option<(String, String)> = store
        .conn()
        .query_row(
            "SELECT title, memory_status FROM course WHERE course_id = ?1",
            [course_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((title, status)) = row else {
        return Err(CoreError::not_found(
            format!("no indexed course with id `{course_id}`"),
            "Call course_list for the course IDs, or memory_index on the course's study-time-memory.md.",
        ));
    };
    if status == "DAMAGED" {
        return Err(CoreError::new(
            "MEMORY_DAMAGED",
            format!("the memory of {title} is damaged, so it cannot be read"),
            "Send STOP-P with memory_validate's rule list and ask the user to run study-planner.",
        ));
    }
    Ok((title, status))
}

/// Normalise a lesson reference: `L5`, `5`, `l05` and `L05` all mean the lesson numbered 5.
fn lesson_for(reference: &str, lessons: &[(String, i64)]) -> Option<String> {
    let r = reference.trim();
    let n: Option<u32> = lesson_number(&r.to_uppercase()).or_else(|| r.parse().ok());
    n.and_then(|n| {
        lessons
            .iter()
            .find(|(id, _)| lesson_number(id) == Some(n))
            .map(|(id, _)| id.clone())
    })
}

fn strip_fields(value: &str, omit: &BTreeSet<String>, brief: bool, is_item: bool) -> String {
    if brief && is_item {
        let cut = [value.find(" :: "), value.find(" | ")]
            .into_iter()
            .flatten()
            .min();
        return match cut {
            Some(i) => value[..i].to_string(),
            None => value.to_string(),
        };
    }
    if omit.is_empty() {
        return value.to_string();
    }
    value
        .split(" | ")
        .enumerate()
        .filter(|(i, seg)| {
            *i == 0
                || seg
                    .split_once(": ")
                    .map(|(k, _)| !omit.contains(k.trim()))
                    .unwrap_or(true)
        })
        .map(|(_, s)| {
            // Also drop ` :: source: ...` style inline fields.
            s.split(" :: ")
                .filter(|p| {
                    p.split_once(": ")
                        .map(|(k, _)| !omit.contains(k.trim()))
                        .unwrap_or(true)
                })
                .collect::<Vec<_>>()
                .join(" :: ")
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Read selected parts of an indexed memory.
pub fn get(
    store: &Store,
    req: &GetRequest,
    session_id: Option<&str>,
    now: DateTime<Utc>,
) -> Result<GetResponse> {
    require_course(store, &req.course_id)?;
    let conn = store.conn();
    let cid = req.course_id.as_str();

    // Blocks present, with their REVs.
    let mut blocks: Vec<(String, i64)> = {
        let mut st = conn.prepare("SELECT block, rev FROM block_state WHERE course_id = ?1")?;
        let rows = st.query_map([cid], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    blocks.sort_by_key(|(b, _)| {
        if b == "COURSE" {
            (0, 0)
        } else {
            (1, lesson_number(b).unwrap_or(u32::MAX))
        }
    });
    let lesson_blocks: Vec<(String, i64)> = blocks.iter().filter(|(b, _)| b != "COURSE").cloned().collect();
    let index: Vec<(String, String)> = {
        let mut st = conn.prepare(
            "SELECT lesson_id, COALESCE(status, '') FROM lesson WHERE course_id = ?1 ORDER BY number",
        )?;
        let rows = st.query_map([cid], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    let all_lessons: Vec<(String, i64)> = index.iter().map(|(id, _)| (id.clone(), 0)).collect();

    let (mut course_parts, mut lesson_parts, course_only) = match &req.preset {
        Some(p) => {
            let (c, l, o) = preset(p).ok_or_else(|| {
                CoreError::invalid_input(format!("unknown preset `{p}`; use one of {}", PRESETS.join(", ")))
            })?;
            (
                c.into_iter().map(String::from).collect::<Vec<_>>(),
                l.into_iter().map(String::from).collect::<Vec<_>>(),
                o,
            )
        }
        None => (vec![], vec![], false),
    };
    if !req.parts.is_empty() {
        lesson_parts = req.parts.clone();
        let explicit_course = req.scope.iter().any(|s| s.eq_ignore_ascii_case("COURSE"));
        if explicit_course {
            course_parts = req
                .parts
                .iter()
                .filter(|p| COURSE_PARTS.contains(&p.as_str()) || *p == "all")
                .cloned()
                .collect();
            if course_parts.is_empty() {
                course_parts = vec!["all".into()];
            }
        } else if req.preset.is_none() {
            course_parts.clear();
        }
    }
    if req.preset.is_none() && req.parts.is_empty() {
        lesson_parts = vec!["all".into()];
        if req.scope.iter().any(|s| s.eq_ignore_ascii_case("COURSE")) {
            course_parts = vec!["all".into()];
        }
    }
    for p in &lesson_parts {
        let base = p.split('.').next().unwrap_or("");
        if !LESSON_PARTS.contains(&base) && !["trouble", "content", "bank", "all"].contains(&base) {
            return Err(CoreError::invalid_input(format!(
                "unknown part `{p}`; lesson parts are {} (plus trouble, content, all, questions.P/X/D)",
                LESSON_PARTS.join(", ")
            )));
        }
    }

    // Scope.
    let mut lessons: Vec<String> = Vec::new();
    let mut items: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut missing = Vec::new();
    let mut pending = Vec::new();
    let mut want_course = !course_parts.is_empty();
    let scope: Vec<String> = if req.scope.is_empty() {
        if course_only {
            vec![]
        } else {
            vec!["planned".into()]
        }
    } else {
        req.scope.clone()
    };
    for s in &scope {
        let s = s.trim();
        if s.eq_ignore_ascii_case("COURSE") {
            want_course = true;
            if course_parts.is_empty() {
                course_parts = vec!["all".into()];
            }
        } else if s.eq_ignore_ascii_case("planned") || s.eq_ignore_ascii_case("all") {
            for (id, status) in &index {
                let has_block = lesson_blocks.iter().any(|(b, _)| b == id);
                if has_block
                    && (s.eq_ignore_ascii_case("all") || status == "COMPLETE" || status == "RESEARCH-PENDING")
                {
                    lessons.push(id.clone());
                } else if !has_block && s.eq_ignore_ascii_case("all") {
                    pending.push(id.clone());
                }
            }
        } else if let Some((lesson, item)) = s.split_once('.') {
            match lesson_for(lesson, &all_lessons) {
                Some(l) => {
                    items.entry(l).or_default().insert(item.to_string());
                }
                None => missing.push(s.to_string()),
            }
        } else {
            match lesson_for(s, &all_lessons) {
                Some(l) if lesson_blocks.iter().any(|(b, _)| *b == l) => lessons.push(l),
                Some(l) => pending.push(l),
                None => missing.push(s.to_string()),
            }
        }
    }
    lessons.dedup();
    let lesson_part_set: Vec<String> = lesson_parts.iter().flat_map(|p| expand_lesson_part(p)).collect();
    let course_part_set: Vec<String> = course_parts.iter().flat_map(|p| expand_course_part(p)).collect();

    let load = |block: &str| -> Result<Vec<LineRow>> {
        let mut st = conn.prepare("SELECT key, value, part, item_id FROM memory_line WHERE course_id = ?1 AND block = ?2 ORDER BY seq")?;
        let rows = st.query_map(params![cid, block], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    };
    let rev_of = |b: &str| blocks.iter().find(|(n, _)| n == b).map(|(_, r)| *r).unwrap_or(0);

    let mut sections: Vec<Section> = Vec::new();
    if want_course && rev_of("COURSE") > 0 {
        let rows = load("COURSE")?;
        for part in &course_part_set {
            let lines: Vec<(String, String)> = rows
                .iter()
                .filter(|r| &r.2 == part)
                .map(|r| (r.0.clone(), r.1.clone()))
                .collect();
            if !lines.is_empty() {
                sections.push(Section {
                    block: "COURSE".into(),
                    rev: rev_of("COURSE"),
                    part: part.clone(),
                    lines,
                });
            }
        }
    }
    let mut ordered: Vec<String> = lessons.clone();
    for l in items.keys() {
        if !ordered.contains(l) {
            ordered.push(l.clone());
        }
    }
    ordered.sort_by_key(|l| lesson_number(l).unwrap_or(u32::MAX));
    for l in &ordered {
        let rows = load(l)?;
        if rows.is_empty() {
            pending.push(l.clone());
            continue;
        }
        if lessons.contains(l) {
            for part in &lesson_part_set {
                let (base, origin) = match part.split_once('.') {
                    Some((b, o)) => (b, Some(o)),
                    None => (part.as_str(), None),
                };
                let lines: Vec<(String, String)> = rows
                    .iter()
                    .filter(|r| r.2 == base)
                    .filter(|r| origin.is_none_or(|o| r.3.as_deref().is_some_and(|id| id.starts_with(o))))
                    .map(|r| (r.0.clone(), r.1.clone()))
                    .collect();
                if !lines.is_empty() {
                    sections.push(Section {
                        block: l.clone(),
                        rev: rev_of(l),
                        part: part.clone(),
                        lines,
                    });
                }
            }
        }
        if let Some(wanted) = items.get(l) {
            let mut found = BTreeSet::new();
            let lines: Vec<(String, String)> = rows
                .iter()
                .filter(|r| {
                    let hit = r.3.as_ref().is_some_and(|id| wanted.contains(id))
                        || wanted.contains(r.0.trim_start_matches(&format!("{l}.")));
                    if hit {
                        found.insert(r.3.clone().unwrap_or_else(|| r.0.clone()));
                    }
                    hit
                })
                .map(|r| (r.0.clone(), r.1.clone()))
                .collect();
            for w in wanted {
                if !found.contains(w) && !found.iter().any(|f| f.ends_with(w.as_str())) {
                    missing.push(format!("{l}.{w}"));
                }
            }
            if !lines.is_empty() {
                let label = format!("items:{}", wanted.iter().cloned().collect::<Vec<_>>().join(","));
                sections.push(Section {
                    block: l.clone(),
                    rev: rev_of(l),
                    part: label,
                    lines,
                });
            }
        }
    }
    pending.sort();
    pending.dedup();

    // Field stripping.
    let omit: BTreeSet<String> = req.omit_fields.iter().map(|s| s.trim().to_string()).collect();
    for s in &mut sections {
        let is_item = s.block != "COURSE" && !matches!(s.part.as_str(), "meta" | "scores");
        for (_, v) in &mut s.lines {
            *v = strip_fields(v, &omit, req.brief, is_item);
        }
    }

    // Delta and budget.
    let fmt_line = |k: &str, v: &str| format!("{k}: {v}\n");
    let mut unchanged = Vec::new();
    let mut saved = 0usize;
    let mut emit: Vec<(usize, String)> = Vec::new(); // (section index, line text)
    let mut section_hash: Vec<(String, String, usize)> = Vec::new();
    for (si, s) in sections.iter().enumerate() {
        let body: String = s.lines.iter().map(|(k, v)| fmt_line(k, v)).collect();
        let hash = sha256_hex(body.as_bytes());
        let key = format!("{cid}/{}:{}", s.block, s.part);
        let toks = estimate_tokens(&body);
        if let Some(sid) = session_id {
            if !req.refresh && session::was_served(store, sid, &key, &hash)? {
                unchanged.push(format!("{} {} (REV {})", s.block, s.part, s.rev));
                saved += toks;
                section_hash.push((key, hash, toks));
                continue;
            }
        }
        section_hash.push((key, hash, toks));
        for (k, v) in &s.lines {
            emit.push((si, fmt_line(k, v)));
        }
    }
    let budget = req.max_tokens.unwrap_or(usize::MAX);
    let mut text = String::new();
    let mut used = 0usize;
    let mut last_block = String::new();
    let mut emitted_upto = req.offset;
    let mut truncated = false;
    let mut complete_sections: BTreeSet<usize> = BTreeSet::new();
    let mut seen_sections: BTreeMap<usize, usize> = BTreeMap::new();
    for (si, _) in &emit {
        *seen_sections.entry(*si).or_default() += 1;
    }
    let mut sent_per_section: BTreeMap<usize, usize> = BTreeMap::new();
    for (i, (si, line)) in emit.iter().enumerate() {
        if i < req.offset {
            *sent_per_section.entry(*si).or_default() += 1;
            continue;
        }
        let s = &sections[*si];
        let header = if s.block != last_block {
            format!("## {} (REV {})\n", s.block, s.rev)
        } else {
            String::new()
        };
        let cost = estimate_tokens(&header) + estimate_tokens(line);
        if used + cost > budget && used > 0 {
            truncated = true;
            break;
        }
        text.push_str(&header);
        text.push_str(line);
        used += cost;
        last_block = s.block.clone();
        emitted_upto = i + 1;
        *sent_per_section.entry(*si).or_default() += 1;
    }
    for (si, n) in &sent_per_section {
        if seen_sections.get(si) == Some(n) {
            complete_sections.insert(*si);
        }
    }
    if let Some(sid) = session_id {
        for si in &complete_sections {
            let (key, hash, toks) = &section_hash[*si];
            session::mark_served(store, sid, key, hash, *toks, now)?;
        }
        session::add_tokens(store, sid, used, saved)?;
    }

    let mut used_blocks: Vec<(String, i64)> = Vec::new();
    for s in &sections {
        if !used_blocks.iter().any(|(b, _)| *b == s.block) {
            used_blocks.push((s.block.clone(), s.rev));
        }
    }
    let note = if !unchanged.is_empty() {
        Some("Parts listed in `unchanged` were already sent in this chat with exactly this content. Reuse them; if they are no longer in view (for example after the chat was compacted), call again with refresh: true.".into())
    } else if text.is_empty() && sections.is_empty() {
        Some("Nothing matched this scope and these parts.".into())
    } else {
        None
    };
    Ok(GetResponse {
        course_id: cid.to_string(),
        tokens_est: used,
        text,
        blocks: used_blocks,
        unchanged,
        pending_lessons: pending,
        missing,
        tokens_saved: saved,
        truncated,
        next_offset: truncated.then_some(emitted_upto),
        note,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct Hit {
    #[serde(rename = "ref")]
    pub reference: String,
    pub lesson: String,
    pub kind: String,
    pub snippet: String,
    pub score: f64,
}

/// Turn free text into a safe FTS5 query: quoted words joined by OR.
fn fts_query(q: &str) -> String {
    let words: Vec<String> = q
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 2)
        .take(24)
        .map(|w| format!("\"{}\"", w.to_lowercase()))
        .collect();
    words.join(" OR ")
}

/// Full-text search over a course's content. Returns compact hits with item references.
pub fn search(
    store: &Store,
    course_id: &str,
    query: &str,
    kinds: &[String],
    limit: usize,
) -> Result<Vec<Hit>> {
    require_course(store, course_id)?;
    let q = fts_query(query);
    if q.is_empty() {
        return Err(CoreError::invalid_input("the query has no searchable words"));
    }
    let mut st = store.conn().prepare(
        "SELECT lesson_id, item_id, kind, snippet(content_fts, 4, '[', ']', '…', 14), bm25(content_fts)
         FROM content_fts WHERE content_fts MATCH ?1 AND course_id = ?2 ORDER BY bm25(content_fts) LIMIT ?3",
    )?;
    let fetch = (limit.max(1) * 4) as i64;
    let rows = st.query_map(params![q, course_id, fetch], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, f64>(4)?,
        ))
    })?;
    let mut hits = Vec::new();
    for row in rows {
        let (lesson, item, kind, snippet, score) = row?;
        if !kinds.is_empty() && !kinds.contains(&kind) {
            continue;
        }
        hits.push(Hit {
            reference: format!("{lesson}.{item}"),
            lesson,
            kind,
            snippet,
            score: (-score * 100.0).round() / 100.0,
        });
        if hits.len() >= limit {
            break;
        }
    }
    Ok(hits)
}

/// A compact overview of an indexed course: the cheapest way to see what is in it.
pub fn outline(store: &Store, course_id: &str) -> Result<String> {
    let (title, status) = require_course(store, course_id)?;
    let conn = store.conn();
    let (code, progress, total, done, updated): (Option<String>, Option<String>, i64, i64, Option<String>) = conn.query_row(
        "SELECT code, memory_progress, lessons_total, lessons_complete, last_updated FROM course WHERE course_id = ?1",
        [course_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
    )?;
    let mut out = format!(
        "{title} ({}) | course_id {course_id} | memory {} {} | planned {done} of {total} | updated {}\n",
        code.unwrap_or_else(|| "no code".into()),
        progress.unwrap_or_default(),
        status,
        updated.unwrap_or_else(|| "not stated".into())
    );
    let mut counts: BTreeMap<String, BTreeMap<String, i64>> = BTreeMap::new();
    {
        let mut st = conn.prepare("SELECT block, part, count(*) FROM memory_line WHERE course_id = ?1 AND block != 'COURSE' AND item_id IS NOT NULL GROUP BY block, part")?;
        let rows = st.query_map([course_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?;
        for row in rows {
            let (b, p, n) = row?;
            counts.entry(b).or_default().insert(p, n);
        }
    }
    let mut st = conn.prepare(
        "SELECT lesson_id, COALESCE(title,''), COALESCE(status,''), COALESCE(verdict_final,''), COALESCE(priority,''), bank_size,
            (SELECT count(*) FROM gap g WHERE g.course_id = l.course_id AND g.lesson_id = l.lesson_id AND g.status = 'OPEN')
         FROM lesson l WHERE course_id = ?1 ORDER BY number",
    )?;
    let rows = st.query_map([course_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, i64>(5)?,
            r.get::<_, i64>(6)?,
        ))
    })?;
    for row in rows {
        let (id, t, s, v, p, bank, gaps) = row?;
        out.push_str(&format!("{id} {s} | {t}"));
        if s != "PENDING" {
            out.push_str(&format!(" | {v} | priority {p} | bank {bank}"));
            if gaps > 0 {
                out.push_str(&format!(" | open gaps {gaps}"));
            }
            if let Some(c) = counts.get(&id) {
                let parts: Vec<String> = c
                    .iter()
                    .filter(|(k, _)| *k != "questions" && *k != "references")
                    .map(|(k, n)| format!("{k} {n}"))
                    .collect();
                out.push_str(&format!(" | {}", parts.join(", ")));
            }
        }
        out.push('\n');
    }
    let course_gaps: i64 = conn.query_row(
        "SELECT count(*) FROM gap WHERE course_id = ?1 AND lesson_id = 'COURSE'",
        [course_id],
        |r| r.get(0),
    )?;
    if course_gaps > 0 {
        out.push_str(&format!("course-level open gaps: {course_gaps}\n"));
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize)]
pub struct CourseRow {
    pub course_id: String,
    pub title: String,
    pub code: Option<String>,
    pub memory_path: String,
    pub memory_status: String,
    pub memory_progress: Option<String>,
    pub lessons_total: i64,
    pub lessons_complete: i64,
    pub last_indexed_at: Option<String>,
    pub last_updated: Option<String>,
    pub last_activity_at: Option<String>,
    pub open_gaps: i64,
}

pub fn course_list(store: &Store) -> Result<Vec<CourseRow>> {
    let mut st = store.conn().prepare(
        "SELECT c.course_id, c.title, c.code, c.memory_path, c.memory_status, c.memory_progress, c.lessons_total,
                c.lessons_complete, c.last_indexed_at, c.last_updated,
                (SELECT max(finished_at) FROM activity a WHERE a.course_id = c.course_id),
                (SELECT count(*) FROM gap g WHERE g.course_id = c.course_id AND g.status = 'OPEN')
         FROM course c ORDER BY c.title",
    )?;
    let rows = st.query_map([], |r| {
        Ok(CourseRow {
            course_id: r.get(0)?,
            title: r.get(1)?,
            code: r.get(2)?,
            memory_path: r.get(3)?,
            memory_status: r.get(4)?,
            memory_progress: r.get(5)?,
            lessons_total: r.get(6)?,
            lessons_complete: r.get(7)?,
            last_indexed_at: r.get(8)?,
            last_updated: r.get(9)?,
            last_activity_at: r.get(10)?,
            open_gaps: r.get(11)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Find the course indexed from a memory file path.
pub fn course_for_path(store: &Store, abs_path: &str) -> Result<Option<String>> {
    Ok(store
        .conn()
        .query_row(
            "SELECT course_id FROM course WHERE memory_path = ?1",
            [abs_path],
            |r| r.get(0),
        )
        .optional()?)
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonRow {
    pub lesson_id: String,
    pub title: Option<String>,
    pub status: Option<String>,
    pub planned: bool,
    pub rev: i64,
    pub verdict_final: Option<String>,
    pub verdict_note: Option<String>,
    pub priority: Option<String>,
    pub priority_reason: Option<String>,
    pub bank_size: i64,
    pub time_weight: Option<f64>,
    pub mastery: Option<f64>,
    pub mastery_evidence: i64,
    pub last_practised: Option<String>,
    pub open_gaps: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GapRow {
    pub lesson_id: String,
    pub gap_id: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResourceRow {
    pub resource_id: String,
    pub file: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub covers: Option<String>,
    pub read_status: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CourseStatus {
    pub course: CourseRow,
    pub lessons: Vec<LessonRow>,
    pub open_gaps: Vec<GapRow>,
    pub resources: Vec<ResourceRow>,
    pub top_difficulties: Vec<String>,
}

pub fn course_status(store: &Store, course_id: &str) -> Result<CourseStatus> {
    require_course(store, course_id)?;
    let course = course_list(store)?
        .into_iter()
        .find(|c| c.course_id == course_id)
        .ok_or_else(|| CoreError::not_found("course vanished", "Retry."))?;
    let conn = store.conn();
    let mut st = conn.prepare(
        "SELECT l.lesson_id, l.title, l.status, l.rev, l.verdict_final, l.verdict_note, l.priority, l.priority_reason,
                l.bank_size, l.time_weight,
                (SELECT avg(m.score) FROM mastery m WHERE m.course_id = l.course_id AND m.lesson_id = l.lesson_id AND m.evidence_n >= 2),
                (SELECT COALESCE(sum(m.evidence_n), 0) FROM mastery m WHERE m.course_id = l.course_id AND m.lesson_id = l.lesson_id),
                (SELECT max(ai.answered_at) FROM attempt_item ai JOIN attempt a ON a.attempt_id = ai.attempt_id
                   WHERE a.course_id = l.course_id AND ai.lesson_id = l.lesson_id),
                (SELECT count(*) FROM gap g WHERE g.course_id = l.course_id AND g.lesson_id = l.lesson_id AND g.status = 'OPEN')
         FROM lesson l WHERE l.course_id = ?1 ORDER BY l.number",
    )?;
    let lessons = st
        .query_map([course_id], |r| {
            let status: Option<String> = r.get(2)?;
            Ok(LessonRow {
                lesson_id: r.get(0)?,
                title: r.get(1)?,
                planned: matches!(status.as_deref(), Some("COMPLETE") | Some("RESEARCH-PENDING")),
                status,
                rev: r.get(3)?,
                verdict_final: r.get(4)?,
                verdict_note: r.get(5)?,
                priority: r.get(6)?,
                priority_reason: r.get(7)?,
                bank_size: r.get(8)?,
                time_weight: r.get(9)?,
                mastery: r.get(10)?,
                mastery_evidence: r.get(11)?,
                last_practised: r.get(12)?,
                open_gaps: r.get(13)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut st = conn.prepare(
        "SELECT g.lesson_id, g.gap_id, COALESCE(g.text,'') FROM gap g LEFT JOIN lesson l ON l.course_id = g.course_id AND l.lesson_id = g.lesson_id
         WHERE g.course_id = ?1 AND g.status = 'OPEN' ORDER BY g.lesson_id = 'COURSE' DESC, l.number, g.gap_id",
    )?;
    let open_gaps = st
        .query_map([course_id], |r| {
            Ok(GapRow {
                lesson_id: r.get(0)?,
                gap_id: r.get(1)?,
                text: r.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut st = conn.prepare("SELECT resource_id, file, type, covers, read_status FROM resource WHERE course_id = ?1 ORDER BY resource_id")?;
    let resources = st
        .query_map([course_id], |r| {
            Ok(ResourceRow {
                resource_id: r.get(0)?,
                file: r.get(1)?,
                kind: r.get(2)?,
                covers: r.get(3)?,
                read_status: r.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut st = conn.prepare(
        "SELECT value FROM memory_line WHERE course_id = ?1 AND block = 'COURSE' AND part = 'difficulties' ORDER BY seq",
    )?;
    let top_difficulties = st
        .query_map([course_id], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .into_iter()
        .filter(|v| v.trim() != "none")
        .collect();
    Ok(CourseStatus {
        course,
        lessons,
        open_gaps,
        resources,
        top_difficulties,
    })
}

/// One flashcard source item, already split into its parts.
#[derive(Debug, Clone, Serialize)]
pub struct CardSource {
    pub lesson_id: String,
    pub item_id: String,
    /// question, tricky, forgettable or formula
    pub kind: String,
    pub title: String,
    pub body: String,
    /// Labelled fields of the item (answer, avoid, hook, use when, objectives, needs, ...).
    pub fields: BTreeMap<String, String>,
}

/// Items that make good flashcards: question banks, traps, easy-to-forget details and formulas.
pub fn card_sources(store: &Store, course_id: &str, scope: &[String]) -> Result<Vec<CardSource>> {
    require_course(store, course_id)?;
    let conn = store.conn();
    let index: Vec<(String, i64)> = {
        let mut st =
            conn.prepare("SELECT lesson_id, number FROM lesson WHERE course_id = ?1 ORDER BY number")?;
        let rows = st.query_map([course_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    let wanted: Vec<String> = if scope.is_empty() {
        index.iter().map(|(l, _)| l.clone()).collect()
    } else {
        scope.iter().filter_map(|s| lesson_for(s, &index)).collect()
    };
    let mut st = conn.prepare(
        "SELECT block, key, value, part, item_id FROM memory_line
         WHERE course_id = ?1 AND part IN ('questions', 'tricky', 'forgettable', 'formulas') ORDER BY block, seq",
    )?;
    let rows = st.query_map([course_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, Option<String>>(4)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (block, _key, value, part, item) = row?;
        if !wanted.contains(&block) {
            continue;
        }
        let sv = crate::memory::model::split_value(&value, false);
        let kind = match part.as_str() {
            "questions" => "question",
            "formulas" => "formula",
            other => other,
        };
        out.push(CardSource {
            lesson_id: block,
            item_id: item.unwrap_or_default(),
            kind: kind.to_string(),
            title: sv.head.first().cloned().unwrap_or_default(),
            body: sv.head.iter().skip(1).cloned().collect::<Vec<_>>().join(" :: "),
            fields: sv.fields.into_iter().collect(),
        });
    }
    out.sort_by_key(|c| lesson_number(&c.lesson_id).unwrap_or(u32::MAX));
    Ok(out)
}
