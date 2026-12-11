//! The memory checker: schema v1 sections 1 to 4 as numbered rules.
//!
//! Every rule has an ID (`R1.3`), a severity, and is reported with the block and line.
//! Structural rules (`R1.*` marked `structural`) mean the file cannot be trusted or
//! rewritten: a half-written block would otherwise replace a good older REV.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Serialize;

use super::model::{block_kind, lesson_number, parse_id_list, BlockKind, Memory, TROUBLE_KINDS};
use super::parse::{ParseIssueKind, Parsed};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Severity {
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub rule: &'static str,
    pub severity: Severity,
    pub block: Option<String>,
    pub line: Option<usize>,
    pub message: String,
}

/// A rule in the catalogue.
pub struct Rule {
    pub id: &'static str,
    pub severity: Severity,
    /// Structural errors stop organise, index and every read.
    pub structural: bool,
    pub summary: &'static str,
}

use Severity::{Error as E, Warn as W};

macro_rules! rules {
    ($($id:literal, $sev:expr, $structural:expr, $summary:literal;)*) => {
        pub const RULES: &[Rule] = &[$(Rule { id: $id, severity: $sev, structural: $structural, summary: $summary }),*];
    };
}

rules! {
    "R1.1", E, true,  "Every block ends with its footer line";
    "R1.2", E, true,  "The footer names the same block as the header";
    "R1.3", E, true,  "No footer without an open block";
    "R1.4", E, true,  "No two different blocks with the same name and REV";
    "R1.5", W, false, "An older REV of a block does not come after a newer one";
    "R1.6", E, true,  "REV is a whole number starting at 1";
    "R1.7", E, true,  "Every line inside a block is key: value";
    "R1.8", E, false, "No blank values (write none, not stated or not found)";
    "R1.9", E, false, "No placeholders such as ..., unchanged, as before or see above";
    "R1.10", E, false, "A key appears once per block";
    "R1.11", E, false, "Lesson block keys start with the block name";
    "R1.12", E, true,  "Block names are COURSE or L followed by the lesson number";
    "R1.13", E, false, "The memory has a COURSE block";
    "R1.14", E, true,  "The text holds at least one block";
    "R1.15", W, false, "No template placeholders left in values (<...>)";
    "R1.16", E, true,  "Header lines are written exactly as the schema shows";
    "R1.17", E, true,  "One memory holds one course (split a combined file)";
    "R2.1", E, false, "The COURSE block has every required key";
    "R2.2", E, false, "memory.schema is study-time/1";
    "R2.3", E, false, "memory.status is IN-PROGRESS or COMPLETE and matches the lesson index";
    "R2.4", E, false, "memory.last.mode is STANDARD or TEST-READY";
    "R2.5", E, false, "Every lesson.index line has title, status, rev, note, final, tier, bank and priority";
    "R2.6", E, false, "lesson.index rev matches the lesson block REV";
    "R2.7", E, false, "Every lesson block is listed in lesson.index";
    "R2.8", W, false, "lesson.index bank matches the number of questions in the block";
    "R2.9", E, false, "resource lines have a valid type and read status";
    "R2.10", E, false, "course.objectives.origin is STATED, RESEARCHED or DERIVED";
    "R3.1", E, false, "A COMPLETE or RESEARCH-PENDING lesson has every required key";
    "R3.2", E, false, "Lesson status is COMPLETE or RESEARCH-PENDING inside a lesson block";
    "R3.3", E, false, "Every question line has its required fields";
    "R3.4", E, false, "Every difficulty line ends with evidence and basis";
    "R3.5", W, false, "basis: RESEARCHED has a URL as evidence";
    "R3.6", E, false, "Depth levels are 1 to 6";
    "R3.7", E, false, "Every reference has a URL";
    "R3.8", W, false, "Questions name objectives that exist in the lesson";
    "R3.9", W, false, "study.time.weight is between 0.5 and 2.0";
    "R3.10", E, false, "study.priority is HIGH, MED or LOW with a reason";
    "R3.11", E, false, "Item IDs are unique within a lesson";
    "R4.1", E, false, "A COMPLETE lesson has at least one concept line";
    "R4.2", E, false, "A COMPLETE lesson has objectives, each with a level";
    "R4.4", W, false, "Every objective has at least 2 questions (3 in TEST-READY mode)";
    "R4.5", W, false, "Every tricky item is exercised by a question";
    "R4.6", E, false, "A COMPLETE lesson has at least 3 difficulty findings";
    "R4.7", E, false, "Score, verdict and research keys are filled, coverage shows its working";
}

pub fn rule(id: &str) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.id == id)
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub ok: bool,
    pub errors: usize,
    pub warnings: usize,
    /// True when the file is damaged and must not be trusted, organised or indexed.
    pub structural: bool,
    pub blocks: usize,
    pub lessons: Vec<String>,
    pub issues: Vec<Issue>,
}

const REQUIRED_COURSE: &[&str] = &[
    "memory.schema",
    "memory.status",
    "memory.last.update",
    "memory.last.update.reason",
    "memory.last.mode",
    "course.title",
    "course.code",
    "course.level",
    "course.institution",
    "course.objectives.origin",
    "course.assessment.format",
    "course.assessment.depth.profile",
    "course.assessment.command.verbs",
    "course.assessment.timing",
];

const REQUIRED_LESSON: &[&str] = &[
    "title",
    "status",
    "sources",
    "prerequisites",
    "objectives.origin",
    "study.priority",
    "study.time.weight",
];

const SCORE_KEYS: &[&str] = &[
    "score.nss",
    "score.note.depth",
    "score.question.depth.max",
    "score.question.depth.typical",
    "score.depth.gap",
    "score.coverage",
    "score.objective.coverage",
    "target.depth",
    "verdict.note",
    "verdict.balance",
    "verdict.bank",
    "verdict.final",
    "research.tier",
    "research.rounds",
];

const INDEX_FIELDS: &[&str] = &[
    "title", "status", "rev", "note", "final", "tier", "bank", "priority",
];
const RESOURCE_TYPES: &[&str] = &[
    "LECTURE-NOTE",
    "SLIDES",
    "ASSIGNMENT",
    "PRACTICE",
    "PAST-PAPER",
    "SYLLABUS",
    "TEXTBOOK",
    "SOLUTIONS",
    "OTHER",
];
const PLACEHOLDERS: &[&str] = &[
    "...",
    "…",
    "unchanged",
    "as before",
    "see above",
    "same as above",
    "tbd",
    "todo",
];

struct Ctx {
    issues: Vec<Issue>,
}

impl Ctx {
    fn add(&mut self, id: &'static str, block: Option<&str>, line: Option<usize>, message: String) {
        let sev = rule(id).map(|r| r.severity).unwrap_or(Severity::Error);
        self.issues.push(Issue {
            rule: id,
            severity: sev,
            block: block.map(String::from),
            line,
            message,
        });
    }
}

fn is_url(s: &str) -> bool {
    s.contains("http://") || s.contains("https://")
}

/// `none`, `not stated` or `not found`: the schema's way of saying a list is empty.
fn is_empty_marker(s: &str) -> bool {
    matches!(
        s.trim().to_ascii_lowercase().as_str(),
        "none" | "not stated" | "not found"
    )
}

fn level_ok(s: &str) -> bool {
    matches!(s.trim().parse::<u32>(), Ok(1..=6))
}

/// Validate parsed text against schema v1.
pub fn validate(parsed: &Parsed) -> Report {
    let mut cx = Ctx { issues: Vec::new() };

    // ---------- section 1: block rules ----------
    for issue in &parsed.issues {
        match issue.kind {
            ParseIssueKind::StrayFooter => cx.add(
                "R1.3",
                None,
                Some(issue.line_no),
                format!("footer with no open block: {}", issue.text),
            ),
            ParseIssueKind::MalformedHeader => cx.add(
                "R1.16",
                None,
                Some(issue.line_no),
                "header line is not in the exact schema form `===== STUDY-TIME-MEMORY | BLOCK: <name> | REV: <n> =====`".into(),
            ),
        }
    }
    if parsed.blocks.is_empty() {
        cx.add("R1.14", None, None, "no Study Time Memory blocks found".into());
    }

    let mut seen: HashMap<(String, String), String> = HashMap::new();
    let mut max_rev_seen: HashMap<String, u32> = HashMap::new();
    for b in &parsed.blocks {
        let name = b.name.as_str();
        let at = Some(name);
        if !b.is_closed() {
            cx.add(
                "R1.1",
                at,
                Some(b.header_line),
                format!(
                    "block {name} REV {} has no `===== END BLOCK: {name} =====` line: it may be half-written",
                    b.rev_text
                ),
            );
        }
        if let Some(f) = &b.footer_name {
            cx.add(
                "R1.2",
                at,
                b.footer_line,
                format!("header says {name} but the footer says {f}"),
            );
        }
        match b.rev {
            Some(r) if r >= 1 => {
                if let Some(&m) = max_rev_seen.get(name) {
                    if r < m {
                        cx.add(
                            "R1.5",
                            at,
                            Some(b.header_line),
                            format!("REV {r} of {name} comes after REV {m}; organise will keep REV {m}"),
                        );
                    }
                }
                let e = max_rev_seen.entry(name.to_string()).or_insert(r);
                *e = (*e).max(r);
            }
            _ => cx.add(
                "R1.6",
                at,
                Some(b.header_line),
                format!("REV `{}` is not a whole number from 1", b.rev_text),
            ),
        }
        let body = b.to_text();
        match seen.get(&(b.name.clone(), b.rev_text.clone())) {
            Some(prev) if *prev != body => cx.add(
                "R1.4",
                at,
                Some(b.header_line),
                format!("two different copies of {name} REV {}", b.rev_text),
            ),
            _ => {
                seen.insert((b.name.clone(), b.rev_text.clone()), body);
            }
        }
        for (ln, text) in &b.bad_lines {
            let short: String = text.chars().take(60).collect();
            cx.add("R1.7", at, Some(*ln), format!("not a `key: value` line: {short}"));
        }
        if block_kind(name) == BlockKind::Unknown {
            cx.add(
                "R1.12",
                at,
                Some(b.header_line),
                format!("`{name}` is not COURSE or a lesson ID like L05"),
            );
        }
    }

    let titles: BTreeSet<&str> = parsed
        .blocks
        .iter()
        .filter(|b| b.name == "COURSE")
        .filter_map(|b| b.get("course.title"))
        .collect();
    if titles.len() > 1 {
        cx.add(
            "R1.17",
            Some("COURSE"),
            None,
            format!(
                "this file holds {} courses ({}); split it into one memory per course with `study-time split` or the memory_split tool",
                titles.len(),
                titles.iter().cloned().collect::<Vec<_>>().join(", ")
            ),
        );
    }

    let memory = Memory::from_parsed(parsed);

    // Line-level rules on current blocks only (older REVs are ignored by every reader).
    for b in &memory.blocks {
        let at = Some(b.name.as_str());
        let mut keys: HashMap<&str, usize> = HashMap::new();
        let is_lesson = matches!(block_kind(&b.name), BlockKind::Lesson(_));
        for l in &b.lines {
            let v = l.value.trim();
            if v.is_empty() {
                cx.add(
                    "R1.8",
                    at,
                    Some(l.line_no),
                    format!("`{}` has a blank value", l.key),
                );
            } else if PLACEHOLDERS.iter().any(|p| v.eq_ignore_ascii_case(p))
                || v.contains("...") && v.len() <= 5
            {
                cx.add(
                    "R1.9",
                    at,
                    Some(l.line_no),
                    format!("`{}` has placeholder `{v}` in place of content", l.key),
                );
            }
            if v.contains("<full URL") || v.contains("<HIGH, MED or LOW>") || v.contains("<the reason") {
                cx.add(
                    "R1.15",
                    at,
                    Some(l.line_no),
                    format!("`{}` still holds a template placeholder", l.key),
                );
            }
            if let Some(first) = keys.insert(l.key.as_str(), l.line_no) {
                cx.add(
                    "R1.10",
                    at,
                    Some(l.line_no),
                    format!("`{}` repeats (first at line {first})", l.key),
                );
            }
            if is_lesson && !l.key.starts_with(&format!("{}.", b.name)) {
                cx.add(
                    "R1.11",
                    at,
                    Some(l.line_no),
                    format!("`{}` does not start with `{}.`", l.key, b.name),
                );
            }
        }
    }

    // ---------- section 2: COURSE ----------
    let test_ready;
    match &memory.course {
        None => {
            if !parsed.blocks.is_empty() {
                cx.add("R1.13", None, None, "no COURSE block".into());
            }
            test_ready = false;
        }
        Some(c) => {
            let at = Some("COURSE");
            for k in REQUIRED_COURSE {
                if c.scalar(k).is_none() {
                    cx.add("R2.1", at, None, format!("missing `{k}`"));
                }
            }
            if let Some(s) = c.scalar("memory.schema") {
                if s.trim() != "study-time/1" {
                    cx.add(
                        "R2.2",
                        at,
                        None,
                        format!("memory.schema is `{s}`, expected study-time/1"),
                    );
                }
            }
            test_ready = c.scalar("memory.last.mode") == Some("TEST-READY");
            if let Some(m) = c.scalar("memory.last.mode") {
                if !matches!(m, "STANDARD" | "TEST-READY") {
                    cx.add(
                        "R2.4",
                        at,
                        None,
                        format!("memory.last.mode `{m}` is not STANDARD or TEST-READY"),
                    );
                }
            }
            if let Some(o) = c.scalar("course.objectives.origin") {
                if !matches!(o, "STATED" | "RESEARCHED" | "DERIVED") {
                    cx.add(
                        "R2.10",
                        at,
                        None,
                        format!("course.objectives.origin `{o}` is not valid"),
                    );
                }
            }
            let mut all_complete = !c.index.is_empty();
            let mut indexed: BTreeSet<&str> = BTreeSet::new();
            for e in &c.index {
                indexed.insert(e.lesson_id.as_str());
                let ln = Some(e.line_no);
                let missing: Vec<&str> = INDEX_FIELDS
                    .iter()
                    .copied()
                    .filter(|f| e.field(f).is_none())
                    .collect();
                if !missing.is_empty() {
                    cx.add(
                        "R2.5",
                        at,
                        ln,
                        format!("lesson.index.{} is missing {}", e.lesson_id, missing.join(", ")),
                    );
                }
                if lesson_number(&e.lesson_id).is_none() {
                    cx.add(
                        "R2.5",
                        at,
                        ln,
                        format!("lesson.index.{} is not a lesson ID", e.lesson_id),
                    );
                }
                let status = e.field("status").unwrap_or("");
                if !matches!(status, "PENDING" | "COMPLETE" | "RESEARCH-PENDING") && !status.is_empty() {
                    cx.add(
                        "R2.5",
                        at,
                        ln,
                        format!("lesson.index.{} status `{status}` is not valid", e.lesson_id),
                    );
                }
                if status != "COMPLETE" {
                    all_complete = false;
                }
                let block_rev = memory.lesson(&e.lesson_id).map(|l| l.rev);
                match (e.rev(), block_rev) {
                    (Some(r), Some(br)) if r != br => cx.add(
                        "R2.6",
                        at,
                        ln,
                        format!(
                            "lesson.index.{} says rev {r} but block {} is REV {br}",
                            e.lesson_id, e.lesson_id
                        ),
                    ),
                    (Some(r), None) if r > 0 => cx.add(
                        "R2.6",
                        at,
                        ln,
                        format!(
                            "lesson.index.{} says rev {r} but there is no {} block",
                            e.lesson_id, e.lesson_id
                        ),
                    ),
                    (_, None) if status == "COMPLETE" || status == "RESEARCH-PENDING" => cx.add(
                        "R2.6",
                        at,
                        ln,
                        format!(
                            "lesson.index.{} is {status} but there is no {} block",
                            e.lesson_id, e.lesson_id
                        ),
                    ),
                    _ => {}
                }
                if let (Some(bank), Some(l)) = (e.bank(), memory.lesson(&e.lesson_id)) {
                    if bank as usize != l.question_count() {
                        cx.add(
                            "R2.8",
                            at,
                            ln,
                            format!(
                                "lesson.index.{} says bank {bank} but the block has {} questions",
                                e.lesson_id,
                                l.question_count()
                            ),
                        );
                    }
                }
            }
            for l in &memory.lessons {
                if !indexed.contains(l.id.as_str()) {
                    cx.add(
                        "R2.7",
                        Some(l.id.as_str()),
                        None,
                        format!("{} has a block but no lesson.index line", l.id),
                    );
                }
            }
            if let Some(s) = c.scalar("memory.status") {
                match s {
                    "COMPLETE" if !all_complete => cx.add(
                        "R2.3",
                        at,
                        None,
                        "memory.status is COMPLETE but some lessons are not COMPLETE".into(),
                    ),
                    "IN-PROGRESS" | "COMPLETE" => {}
                    other => cx.add("R2.3", at, None, format!("memory.status `{other}` is not valid")),
                }
            }
            for (id, sv, ln) in &c.resources {
                let ty = sv.field("type").unwrap_or("");
                let read = sv.field("read").unwrap_or("");
                if sv.field("file").is_none() || !RESOURCE_TYPES.contains(&ty) {
                    cx.add(
                        "R2.9",
                        at,
                        Some(*ln),
                        format!("resource.{id} needs file and a valid type (got `{ty}`)"),
                    );
                }
                if !matches!(read, "INDEXED" | "FULL" | "FAILED") {
                    cx.add(
                        "R2.9",
                        at,
                        Some(*ln),
                        format!("resource.{id} read `{read}` is not INDEXED, FULL or FAILED"),
                    );
                }
            }
            for (id, v, ln) in c.list("course.objective") {
                let sv = super::model::split_value(v, false);
                if !sv.field("level").is_some_and(level_ok) {
                    cx.add(
                        "R3.6",
                        at,
                        Some(*ln),
                        format!("course.objective.{id} needs level 1 to 6"),
                    );
                }
            }
            for (id, v, ln) in c.list("course.reference") {
                // `none` is how the schema says "no course-level references" (rule 5).
                if !is_url(v) && !is_empty_marker(v) {
                    cx.add("R3.7", at, Some(*ln), format!("course.reference.{id} has no URL"));
                }
            }
        }
    }

    // ---------- sections 3 and 4: lessons ----------
    let min_q = if test_ready { 3 } else { 2 };
    for l in &memory.lessons {
        let at = Some(l.id.as_str());
        let status = l.status();
        let complete = status == "COMPLETE";
        if !matches!(status, "COMPLETE" | "RESEARCH-PENDING") {
            cx.add(
                "R3.2",
                at,
                None,
                format!(
                    "{}.status is `{status}`; a written lesson block is COMPLETE or RESEARCH-PENDING",
                    l.id
                ),
            );
        }
        for k in REQUIRED_LESSON {
            if l.scalar(k).is_none() {
                cx.add("R3.1", at, None, format!("missing `{}.{k}`", l.id));
            }
        }
        let mut ids: BTreeMap<&str, usize> = BTreeMap::new();
        for it in &l.items {
            if let Some(first) = ids.insert(it.id.as_str(), it.line_no) {
                cx.add(
                    "R3.11",
                    at,
                    Some(it.line_no),
                    format!("item ID {} is used twice (first at line {first})", it.full_id()),
                );
            }
        }
        let objectives: BTreeSet<&str> = l.items_of("objective").map(|o| o.id.as_str()).collect();
        for o in l.items_of("objective") {
            if !o.field("level").is_some_and(level_ok) {
                cx.add(
                    "R4.2",
                    at,
                    Some(o.line_no),
                    format!("objective {} needs a level from 1 to 6", o.full_id()),
                );
            }
        }
        for q in l.items_of("question") {
            let mut need = vec!["type", "marks", "level", "objectives", "needs", "answer"];
            match q.origin() {
                "P" => need.extend(["source", "verb", "answerable", "answer.basis"]),
                "X" => need.push("url"),
                "D" => need.push("modelled.on"),
                _ => {}
            }
            let missing: Vec<&str> = need.into_iter().filter(|f| q.field(f).is_none()).collect();
            if !missing.is_empty() {
                cx.add(
                    "R3.3",
                    at,
                    Some(q.line_no),
                    format!("question {} is missing {}", q.full_id(), missing.join(", ")),
                );
            }
            if let Some(lv) = q.field("level") {
                if !level_ok(lv) {
                    cx.add(
                        "R3.6",
                        at,
                        Some(q.line_no),
                        format!("question {} level `{lv}` is not 1 to 6", q.full_id()),
                    );
                }
            }
            for o in q.list_field("objectives") {
                if !objectives.contains(o.as_str()) && !o.starts_with("CO") {
                    cx.add(
                        "R3.8",
                        at,
                        Some(q.line_no),
                        format!(
                            "question {} names objective {o}, which is not in {}",
                            q.full_id(),
                            l.id
                        ),
                    );
                }
            }
        }
        for kind in TROUBLE_KINDS {
            for d in l.items_of(kind) {
                let ev = d.field("evidence");
                let basis = d.field("basis");
                if ev.is_none() || basis.is_none() {
                    cx.add(
                        "R3.4",
                        at,
                        Some(d.line_no),
                        format!("{} needs `evidence:` and `basis:`", d.full_id()),
                    );
                }
                if basis == Some("RESEARCHED") && !ev.is_some_and(is_url) {
                    cx.add(
                        "R3.5",
                        at,
                        Some(d.line_no),
                        format!(
                            "{} says basis RESEARCHED but its evidence has no URL",
                            d.full_id()
                        ),
                    );
                }
            }
        }
        for r in l.items_of("reference") {
            if !r.field("url").is_some_and(is_url) && !is_empty_marker(&r.value) {
                cx.add(
                    "R3.7",
                    at,
                    Some(r.line_no),
                    format!("reference {} has no URL", r.full_id()),
                );
            }
        }
        if let Some(w) = l.scalar("study.time.weight") {
            match w.trim().parse::<f64>() {
                Ok(x) if (0.5..=2.0).contains(&x) => {}
                _ => cx.add(
                    "R3.9",
                    at,
                    None,
                    format!("{}.study.time.weight `{w}` is not between 0.5 and 2.0", l.id),
                ),
            }
        }
        if let Some(p) = l.scalar("study.priority") {
            let level = p.split(" :: ").next().unwrap_or("").trim();
            if !matches!(level, "HIGH" | "MED" | "LOW") || !p.contains(" :: ") {
                cx.add(
                    "R3.10",
                    at,
                    None,
                    format!("{}.study.priority should be `HIGH, MED or LOW :: reason`", l.id),
                );
            }
        }

        if !complete {
            continue;
        }
        if l.items_of("concept").next().is_none() {
            cx.add(
                "R4.1",
                at,
                None,
                format!("{} is COMPLETE but has no concept lines", l.id),
            );
        }
        if objectives.is_empty() {
            cx.add(
                "R4.2",
                at,
                None,
                format!("{} is COMPLETE but has no objectives", l.id),
            );
        }
        for o in &objectives {
            let n = l
                .items_of("question")
                .filter(|q| q.list_field("objectives").iter().any(|x| x == o))
                .count();
            if n < min_q {
                cx.add(
                    "R4.4",
                    at,
                    None,
                    format!(
                        "objective {}.{o} has {n} question(s); at least {min_q} are needed",
                        l.id
                    ),
                );
            }
        }
        for t in l.items_of("tricky") {
            let used = l
                .items_of("question")
                .any(|q| q.list_field("needs").iter().any(|n| n == &t.id));
            if !used {
                cx.add(
                    "R4.5",
                    at,
                    Some(t.line_no),
                    format!("tricky item {} is not exercised by any question", t.full_id()),
                );
            }
        }
        let findings: usize = TROUBLE_KINDS.iter().map(|k| l.items_of(k).count()).sum();
        if findings < 3 {
            cx.add(
                "R4.6",
                at,
                None,
                format!(
                    "{} has {findings} difficulty finding(s); at least 3 are needed",
                    l.id
                ),
            );
        }
        let missing: Vec<&str> = SCORE_KEYS
            .iter()
            .copied()
            .filter(|k| l.scalar(k).is_none())
            .collect();
        if !missing.is_empty() {
            cx.add(
                "R4.7",
                at,
                None,
                format!("{} is missing {}", l.id, missing.join(", ")),
            );
        }
        if let Some(c) = l.scalar("score.coverage") {
            if !c.contains("working:") {
                cx.add(
                    "R4.7",
                    at,
                    None,
                    format!("{}.score.coverage does not show its working", l.id),
                );
            }
        }
    }

    finish(cx.issues, parsed, &memory)
}

fn finish(mut issues: Vec<Issue>, parsed: &Parsed, memory: &Memory) -> Report {
    issues.sort_by(|a, b| b.severity.cmp(&a.severity).then(a.line.cmp(&b.line)));
    let errors = issues.iter().filter(|i| i.severity == Severity::Error).count();
    let warnings = issues.len() - errors;
    let structural = issues.iter().any(|i| rule(i.rule).is_some_and(|r| r.structural));
    Report {
        ok: errors == 0,
        errors,
        warnings,
        structural,
        blocks: parsed.blocks.len(),
        lessons: memory.lessons.iter().map(|l| l.id.clone()).collect(),
        issues,
    }
}

/// The trouble IDs (difficult, tricky, forgettable) of a lesson, for other modules.
pub fn trouble_ids(memory: &Memory, lesson: &str) -> Vec<String> {
    memory
        .lesson(lesson)
        .map(|l| {
            l.items
                .iter()
                .filter(|i| TROUBLE_KINDS.contains(&i.group.as_str()))
                .map(|i| i.full_id())
                .collect()
        })
        .unwrap_or_default()
}

/// IDs listed in a value, used by callers that check references.
pub fn ids_in(value: &str) -> Vec<String> {
    parse_id_list(value)
}
