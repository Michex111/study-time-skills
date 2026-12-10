//! Split a combined file holding several courses into one memory per course.
//!
//! Blocks belong to the course whose COURSE block came before them in the file.
//! A COURSE block with a different `course.title` starts (or returns to) another course.

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::organise::canonical_text;
use super::parse::{parse, Parsed, RawBlock};
use crate::error::{CoreError, Result};
use crate::fsutil;
use crate::util::slug;

#[derive(Debug, Clone, Serialize)]
pub struct SplitPart {
    pub title: String,
    pub slug: String,
    pub text: String,
    pub blocks: usize,
}

pub fn split_text(text: &str) -> Vec<SplitPart> {
    let parsed = parse(text);
    let mut groups: Vec<(String, Vec<RawBlock>)> = Vec::new();
    let mut cur: Option<usize> = None;
    for b in &parsed.blocks {
        if b.name == "COURSE" {
            let title = b.get("course.title").unwrap_or("untitled course").to_string();
            let idx = match groups.iter().position(|(t, _)| *t == title) {
                Some(i) => i,
                None => {
                    groups.push((title, Vec::new()));
                    groups.len() - 1
                }
            };
            cur = Some(idx);
        }
        let idx = match cur {
            Some(i) => i,
            None => {
                groups.push(("untitled course".into(), Vec::new()));
                cur = Some(groups.len() - 1);
                groups.len() - 1
            }
        };
        groups[idx].1.push(b.clone());
    }
    let mut used = std::collections::HashSet::new();
    groups
        .into_iter()
        .map(|(title, blocks)| {
            let p = Parsed {
                blocks,
                issues: vec![],
                outside: vec![],
            };
            let mut s = slug(&title);
            let base = s.clone();
            let mut n = 2;
            while !used.insert(s.clone()) {
                s = format!("{base}-{n}");
                n += 1;
            }
            SplitPart {
                blocks: p.blocks.len(),
                text: canonical_text(&p).text,
                title,
                slug: s,
            }
        })
        .collect()
}

/// Write each course to `<out_dir>/<slug>/study-time-memory.md`. Existing files are backed up first.
pub fn split_file(path: &Path, out_dir: &Path, keep_backups: usize) -> Result<Vec<(SplitPart, PathBuf)>> {
    let text = fsutil::read_text(path)?;
    let parts = split_text(&text);
    if parts.is_empty() {
        return Err(CoreError::new(
            "NO_BLOCKS",
            "no memory blocks found",
            "Check the file is a Study Time Memory.",
        ));
    }
    let mut out = Vec::new();
    for p in parts {
        let dest = out_dir.join(&p.slug).join("study-time-memory.md");
        fsutil::backup(&dest, keep_backups)?;
        fsutil::atomic_write(&dest, p.text.as_bytes())?;
        out.push((p, dest));
    }
    Ok(out)
}
