//! Rewrite a memory in canonical form.
//!
//! * only the highest REV of each block is kept;
//! * COURSE first, then lessons by number, then anything else by name;
//! * every key keeps its original order and its exact value: content never changes;
//! * text outside blocks is kept, at the top, so nothing is lost;
//! * files are backed up first and written atomically.
//!
//! A file with structural errors (a block without its footer, two different copies of
//! the same REV, ...) is refused: rewriting it could let a half-written block win.

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::model::{current_blocks, Memory};
use super::parse::{parse, Parsed};
use super::validate::{validate, Report};
use crate::error::{CoreError, Result};
use crate::fsutil;

#[derive(Debug, Clone, Serialize)]
pub struct Organised {
    pub text: String,
    pub blocks: Vec<(String, u32)>,
    /// Older copies that were dropped: (block, rev).
    pub dropped: Vec<(String, String)>,
    pub outside_lines: usize,
}

/// Canonical text for parsed blocks (no validation).
pub fn canonical_text(parsed: &Parsed) -> Organised {
    let current = current_blocks(parsed);
    let mut text = String::new();
    for (_, l) in &parsed.outside {
        text.push_str(l);
        text.push('\n');
    }
    if !parsed.outside.is_empty() {
        text.push('\n');
    }
    for (i, b) in current.iter().enumerate() {
        if i > 0 {
            text.push('\n');
        }
        text.push_str(&b.to_text());
    }
    let kept: Vec<(String, u32)> = current
        .iter()
        .map(|b| (b.name.clone(), b.rev.unwrap_or(0)))
        .collect();
    // Each current block accounts for one parsed copy; every other copy was dropped.
    let mut used = vec![false; parsed.blocks.len()];
    for c in &current {
        if let Some(i) = parsed.blocks.iter().enumerate().rposition(|(i, b)| {
            !used[i] && b.name == c.name && b.rev_text == c.rev_text && b.lines == c.lines
        }) {
            used[i] = true;
        }
    }
    let dropped: Vec<(String, String)> = parsed
        .blocks
        .iter()
        .zip(&used)
        .filter(|(_, u)| !**u)
        .map(|(b, _)| (b.name.clone(), b.rev_text.clone()))
        .collect();
    Organised {
        text,
        blocks: kept,
        dropped,
        outside_lines: parsed.outside.len(),
    }
}

fn refuse(report: &Report) -> CoreError {
    CoreError::new(
        "MEMORY_DAMAGED",
        format!(
            "the memory has {} structural error(s), so it cannot be trusted or rewritten",
            report
                .issues
                .iter()
                .filter(|i| crate::memory::validate::rule(i.rule).is_some_and(|r| r.structural))
                .count()
        ),
        "Run study-planner to rewrite the damaged block in full, or restore a copy from .study-time/backups.",
    )
    .with_details(serde_json::to_value(report).unwrap_or_default())
}

/// Organise text in memory. Refuses structurally damaged text.
pub fn organise_text(text: &str) -> Result<(Organised, Report)> {
    let parsed = parse(text);
    let report = validate(&parsed);
    if report.structural {
        return Err(refuse(&report));
    }
    Ok((canonical_text(&parsed), report))
}

#[derive(Debug, Clone, Serialize)]
pub struct OrganiseFileResult {
    pub path: PathBuf,
    pub changed: bool,
    pub backup: Option<PathBuf>,
    pub organised: Organised,
    pub report: Report,
}

/// Organise a file in place (backup, then atomic write). Nothing is written when it is already canonical.
pub fn organise_file(path: &Path, keep_backups: usize) -> Result<OrganiseFileResult> {
    let original = fsutil::read_text(path)?;
    let (organised, report) = organise_text(&original)?;
    let changed = organised.text != original;
    let mut backup = None;
    if changed {
        backup = fsutil::backup(path, keep_backups)?;
        fsutil::atomic_write(path, organised.text.as_bytes())?;
    }
    Ok(OrganiseFileResult {
        path: path.to_path_buf(),
        changed,
        backup,
        organised,
        report,
    })
}

/// Load the current memory from text, refusing damaged text.
pub fn load_trusted(text: &str) -> Result<(Memory, Report)> {
    let parsed = parse(text);
    let report = validate(&parsed);
    if report.structural {
        return Err(refuse(&report));
    }
    Ok((Memory::from_parsed(&parsed), report))
}
