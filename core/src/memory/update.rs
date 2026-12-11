//! Dynamic memory updates: write one block, or patch a few keys, without the model
//! having to resend the whole memory.
//!
//! The file on disk still follows schema rule 3 ("always write a whole block"): these
//! functions build the whole new block and rewrite the file in canonical form. What
//! they save is the model's output: study-planner sends one lesson block (or a handful
//! of changed keys) instead of every block, and the COURSE block's derived lines
//! (`lesson.index.*`, `memory.status`, `memory.last.update`) are kept in step here.

use std::collections::BTreeSet;

use serde::Serialize;

use super::model::{block_kind, current_blocks, split_value, BlockKind, LessonView, Memory};
use super::organise::canonical_text;
use super::parse::{parse, split_key_value, Line, Parsed, RawBlock};
use super::validate::{validate, Report, Severity};
use crate::error::{CoreError, Result};

#[derive(Debug, Clone)]
pub struct UpdateOptions {
    /// Keep `lesson.index.*`, `memory.status` and `memory.last.update` in step with the lesson blocks.
    pub sync_index: bool,
    /// Today's date as YYYY-MM-DD (passed in so tests can fix it).
    pub today: String,
    /// `memory.last.update.reason` to set when the COURSE block changes. `None` keeps the current one.
    pub reason: Option<String>,
    /// Write even when the blocks being written have ERROR findings.
    pub allow_errors: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateOutcome {
    pub text: String,
    /// Blocks written, with their new REV.
    pub written: Vec<(String, u32)>,
    /// REVs that were raised because the given REV was not above the current one.
    pub rev_adjusted: Vec<(String, u32, u32)>,
    /// lesson.index lines rewritten by the sync.
    pub index_synced: Vec<String>,
    pub report: Report,
}

fn closed_or_refuse(p: &Parsed) -> Result<()> {
    if p.blocks.is_empty() {
        return Err(CoreError::new(
            "NO_BLOCKS",
            "the text holds no memory blocks",
            "Send whole blocks, each with its `===== STUDY-TIME-MEMORY | BLOCK: ... | REV: n =====` header and END line.",
        ));
    }
    for b in &p.blocks {
        // Say exactly what is wrong, with the line, so the block can be fixed in one try.
        let mut problems: Vec<String> = Vec::new();
        if !b.is_closed() {
            problems.push(format!(
                "no `===== END BLOCK: {} =====` line after the header on line {}",
                b.name, b.header_line
            ));
        }
        if let (Some(f), Some(ln)) = (&b.footer_name, b.footer_line) {
            problems.push(format!(
                "line {ln}: the END line names {f}, but this block is {}; write `===== END BLOCK: {} =====`",
                b.name, b.name
            ));
        }
        for (ln, text) in b.bad_lines.iter().take(5) {
            let short: String = text.chars().take(60).collect();
            problems.push(format!("line {ln} is not `key: value`: {short}"));
        }
        if b.bad_lines.len() > 5 {
            problems.push(format!(
                "{} more lines are not `key: value`",
                b.bad_lines.len() - 5
            ));
        }
        if !problems.is_empty() {
            return Err(CoreError::new(
                "BLOCK_INCOMPLETE",
                format!("block {} is not complete: {}", b.name, problems.join("; ")),
                "Fix those lines and send the whole block again.",
            )
            .with_details(serde_json::json!({ "block": b.name, "problems": problems })));
        }
        if block_kind(&b.name) == BlockKind::Unknown {
            return Err(CoreError::invalid_input(format!(
                "`{}` is not COURSE or a lesson ID like L05",
                b.name
            )));
        }
    }
    Ok(())
}

/// Merge `incoming` blocks into the memory `existing` text and return the new canonical text.
pub fn write_blocks(existing: &str, incoming: &str, opts: &UpdateOptions) -> Result<UpdateOutcome> {
    let base = parse(existing);
    let base_report = validate(&base);
    if base_report.structural && !base.blocks.is_empty() {
        return Err(CoreError::new(
            "MEMORY_DAMAGED",
            "the existing memory file is damaged, so blocks cannot be merged into it",
            "Restore a copy from .study-time/backups, or rewrite the damaged block in full with memory_write_block.",
        )
        .with_details(serde_json::to_value(&base_report).unwrap_or_default()));
    }
    let new = parse(incoming);
    closed_or_refuse(&new)?;

    let mut blocks = current_blocks(&base);
    let mut written = Vec::new();
    let mut adjusted = Vec::new();
    let mut touched: BTreeSet<String> = BTreeSet::new();
    for mut nb in current_blocks(&new) {
        let cur_rev = blocks
            .iter()
            .find(|b| b.name == nb.name)
            .and_then(|b| b.rev)
            .unwrap_or(0);
        let given = nb.rev.unwrap_or(0);
        if given <= cur_rev {
            let r = cur_rev + 1;
            adjusted.push((nb.name.clone(), given, r));
            nb.rev = Some(r);
            nb.rev_text = r.to_string();
        }
        touched.insert(nb.name.clone());
        written.push((nb.name.clone(), nb.rev.unwrap_or(1)));
        blocks.retain(|b| b.name != nb.name);
        blocks.push(nb);
    }
    finish(base, blocks, written, adjusted, touched, opts)
}

/// Patch one block: set or replace keys, remove keys, then write it as a new REV.
/// Keys inside a lesson block may be given without the lesson prefix (`verdict.final` for `L05.verdict.final`).
pub fn patch_block(
    existing: &str,
    block: &str,
    set: &[(String, String)],
    remove: &[String],
    opts: &UpdateOptions,
) -> Result<UpdateOutcome> {
    let base = parse(existing);
    let base_report = validate(&base);
    if base_report.structural {
        return Err(CoreError::new(
            "MEMORY_DAMAGED",
            "the memory file is damaged, so it cannot be patched",
            "Restore a copy from .study-time/backups, or rewrite the block in full with memory_write_block.",
        )
        .with_details(serde_json::to_value(&base_report).unwrap_or_default()));
    }
    let mut blocks = current_blocks(&base);
    let Some(pos) = blocks.iter().position(|b| b.name == block) else {
        return Err(CoreError::not_found(
            format!("block {block} is not in the memory"),
            "Write a new block in full with memory_write_block.",
        ));
    };
    let is_lesson = matches!(block_kind(block), BlockKind::Lesson(_));
    let full = |k: &str| -> String {
        if is_lesson && !k.starts_with(&format!("{block}.")) {
            format!("{block}.{k}")
        } else {
            k.to_string()
        }
    };
    let mut b = blocks[pos].clone();
    for k in remove {
        let k = full(k);
        let before = b.lines.len();
        b.lines.retain(|l| l.key != k);
        if b.lines.len() == before {
            return Err(CoreError::not_found(
                format!("key `{k}` is not in block {block}"),
                "Check the key name.",
            ));
        }
    }
    for (k, v) in set {
        let k = full(k);
        if split_key_value(&format!("{k}: x")).is_none() {
            return Err(CoreError::invalid_input(format!("`{k}` is not a valid key")));
        }
        if v.contains('\n') {
            return Err(CoreError::invalid_input(format!(
                "the value for `{k}` has a line break; one key per line"
            )));
        }
        upsert(&mut b, &k, v.trim());
    }
    let r = b.rev.unwrap_or(0) + 1;
    b.rev = Some(r);
    b.rev_text = r.to_string();
    let mut touched = BTreeSet::new();
    touched.insert(block.to_string());
    blocks[pos] = b;
    finish(base, blocks, vec![(block.to_string(), r)], vec![], touched, opts)
}

/// Replace a key's value in place, or insert it after the last key of the same group.
fn upsert(b: &mut RawBlock, key: &str, value: &str) {
    if let Some(l) = b.lines.iter_mut().find(|l| l.key == key) {
        l.value = value.to_string();
        return;
    }
    let group = key.rsplit_once('.').map(|(g, _)| g).unwrap_or(key);
    let at = b
        .lines
        .iter()
        .rposition(|l| l.key.rsplit_once('.').map(|(g, _)| g) == Some(group));
    let line = Line {
        key: key.to_string(),
        value: value.to_string(),
        line_no: 0,
    };
    match at {
        Some(i) => b.lines.insert(i + 1, line),
        None => b.lines.push(line),
    }
}

/// The `lesson.index` value derived from a lesson block, keeping any extra fields of the old line.
fn index_value(l: &LessonView, old: Option<&str>) -> String {
    let get = |k: &str, default: &str| {
        l.scalar(k)
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| default.to_string())
    };
    let priority = l
        .scalar("study.priority")
        .map(|p| p.split(" :: ").next().unwrap_or("").trim().to_string())
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| "not set".into());
    let mut fields: Vec<(String, String)> = vec![
        ("title".into(), get("title", "not stated")),
        ("status".into(), get("status", "PENDING")),
        ("rev".into(), l.rev.to_string()),
        ("note".into(), get("verdict.note", "not scored")),
        ("final".into(), get("verdict.final", "not scored")),
        ("tier".into(), get("research.tier", "not set")),
        ("bank".into(), l.question_count().to_string()),
        ("priority".into(), priority),
    ];
    if let Some(old) = old {
        for (k, v) in split_value(old, true).fields {
            if !fields.iter().any(|(fk, _)| *fk == k) {
                fields.push((k, v));
            }
        }
    }
    fields
        .into_iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect::<Vec<_>>()
        .join(" | ")
}

fn finish(
    base: Parsed,
    mut blocks: Vec<RawBlock>,
    written: Vec<(String, u32)>,
    adjusted: Vec<(String, u32, u32)>,
    mut touched: BTreeSet<String>,
    opts: &UpdateOptions,
) -> Result<UpdateOutcome> {
    let mut written = written;
    let mut index_synced = Vec::new();
    if opts.sync_index {
        let tmp = Parsed {
            blocks: blocks.clone(),
            issues: vec![],
            outside: vec![],
        };
        let mem = Memory::from_parsed(&tmp);
        if let Some(ci) = blocks.iter().position(|b| b.name == "COURSE") {
            let mut course = blocks[ci].clone();
            let original = course.lines.clone();
            for l in &mem.lessons {
                let key = format!("lesson.index.{}", l.id);
                let old = course
                    .lines
                    .iter()
                    .find(|x| x.key == key)
                    .map(|x| x.value.clone());
                let v = index_value(l, old.as_deref());
                if old.as_deref() != Some(v.as_str()) {
                    upsert(&mut course, &key, &v);
                    index_synced.push(l.id.clone());
                }
            }
            let statuses: Vec<String> = course
                .lines
                .iter()
                .filter(|x| x.key.starts_with("lesson.index."))
                .map(|x| {
                    split_value(&x.value, true)
                        .field("status")
                        .unwrap_or("")
                        .to_string()
                })
                .collect();
            if !statuses.is_empty() {
                let status = if statuses.iter().all(|s| s == "COMPLETE") {
                    "COMPLETE"
                } else {
                    "IN-PROGRESS"
                };
                upsert(&mut course, "memory.status", status);
            }
            if course.lines != original || touched.contains("COURSE") {
                if course.lines != original {
                    upsert(&mut course, "memory.last.update", &opts.today);
                    if let Some(r) = &opts.reason {
                        upsert(&mut course, "memory.last.update.reason", r);
                    }
                }
                if !touched.contains("COURSE") {
                    let r = course.rev.unwrap_or(0) + 1;
                    course.rev = Some(r);
                    course.rev_text = r.to_string();
                    written.push(("COURSE".into(), r));
                    touched.insert("COURSE".into());
                } else if let Some(w) = written.iter_mut().find(|(n, _)| n == "COURSE") {
                    w.1 = course.rev.unwrap_or(1);
                }
                blocks[ci] = course;
            }
        }
    }

    let merged = Parsed {
        blocks,
        issues: vec![],
        outside: base.outside.clone(),
    };
    let text = canonical_text(&merged).text;
    let report = validate(&parse(&text));
    if !opts.allow_errors {
        let bad: Vec<_> = report
            .issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .filter(|i| {
                i.block.as_ref().is_some_and(|b| touched.contains(b))
                    || (i.block.is_none() && touched.contains("COURSE"))
            })
            .cloned()
            .collect();
        if !bad.is_empty() {
            return Err(CoreError::new(
                "BLOCK_INVALID",
                format!(
                    "{} error(s) in the block(s) being written; nothing was saved",
                    bad.len()
                ),
                "Fix each listed rule and send the block again (or pass allow_errors to save anyway).",
            )
            .with_details(serde_json::json!({ "issues": bad })));
        }
    }
    Ok(UpdateOutcome {
        text,
        written,
        rev_adjusted: adjusted,
        index_synced,
        report,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct FileUpdate {
    pub path: std::path::PathBuf,
    pub created: bool,
    pub backup: Option<std::path::PathBuf>,
    pub written: Vec<(String, u32)>,
    pub rev_adjusted: Vec<(String, u32, u32)>,
    pub index_synced: Vec<String>,
    pub errors: usize,
    pub warnings: usize,
    pub issues: Vec<super::validate::Issue>,
}

fn save(path: &std::path::Path, out: UpdateOutcome, keep_backups: usize) -> Result<FileUpdate> {
    let created = !path.exists();
    let backup = crate::fsutil::backup(path, keep_backups)?;
    crate::fsutil::atomic_write(path, out.text.as_bytes())?;
    Ok(FileUpdate {
        path: path.to_path_buf(),
        created,
        backup,
        written: out.written,
        rev_adjusted: out.rev_adjusted,
        index_synced: out.index_synced,
        errors: out.report.errors,
        warnings: out.report.warnings,
        issues: out.report.issues,
    })
}

/// Merge whole blocks into a memory file (created if missing). Backup first, atomic write.
pub fn write_blocks_file(
    path: &std::path::Path,
    incoming: &str,
    opts: &UpdateOptions,
    keep_backups: usize,
) -> Result<FileUpdate> {
    let existing = if path.exists() {
        crate::fsutil::read_text(path)?
    } else {
        String::new()
    };
    let out = write_blocks(&existing, incoming, opts)?;
    save(path, out, keep_backups)
}

/// Patch keys of one block in a memory file. Backup first, atomic write.
pub fn patch_block_file(
    path: &std::path::Path,
    block: &str,
    set: &[(String, String)],
    remove: &[String],
    opts: &UpdateOptions,
    keep_backups: usize,
) -> Result<FileUpdate> {
    let existing = crate::fsutil::read_text(path)?;
    let out = patch_block(&existing, block, set, remove, opts)?;
    save(path, out, keep_backups)
}
