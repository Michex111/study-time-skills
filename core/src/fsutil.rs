//! Safe file writes: back up first, write to a temporary file, then rename over the target.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::error::Result;

/// Write `data` to `path` atomically: temp file in the same folder, flush, rename.
pub fn atomic_write(path: &Path, data: &[u8]) -> Result<()> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    let tmp = dir.join(format!(".{name}.tmp-{}", std::process::id()));
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

/// The backup folder for a memory file: `<folder>/.study-time/backups/`.
pub fn backup_dir(memory_path: &Path) -> PathBuf {
    memory_path
        .parent()
        .unwrap_or(Path::new("."))
        .join(".study-time")
        .join("backups")
}

/// Copy `path` into its backup folder as `<stem>.<timestamp>.md`, keeping the newest `keep` copies.
/// Returns the backup path, or `None` when the file does not exist yet.
pub fn backup(path: &Path, keep: usize) -> Result<Option<PathBuf>> {
    if !path.is_file() {
        return Ok(None);
    }
    let dir = backup_dir(path);
    fs::create_dir_all(&dir)?;
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "memory".into());
    let ts = chrono::Utc::now().format("%Y%m%dT%H%M%S%.3fZ");
    let mut dest = dir.join(format!("{stem}.{ts}.md"));
    let mut n = 1;
    while dest.exists() {
        dest = dir.join(format!("{stem}.{ts}-{n}.md"));
        n += 1;
    }
    fs::copy(path, &dest)?;
    prune(&dir, &format!("{stem}."), keep)?;
    Ok(Some(dest))
}

fn prune(dir: &Path, prefix: &str, keep: usize) -> Result<()> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(prefix))
        })
        .collect();
    files.sort();
    while files.len() > keep.max(1) {
        let old = files.remove(0);
        let _ = fs::remove_file(old);
    }
    Ok(())
}

/// Read a text file as UTF-8, dropping a byte-order mark.
pub fn read_text(path: &Path) -> Result<String> {
    let bytes = fs::read(path)?;
    let s = String::from_utf8_lossy(&bytes).into_owned();
    Ok(s.strip_prefix('\u{feff}').map(String::from).unwrap_or(s))
}

/// Short hex SHA-256.
pub fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let d = Sha256::digest(data);
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// Absolute, normalised path text used as an identity (works before the file exists).
pub fn abs_path(path: &Path) -> PathBuf {
    if let Ok(p) = fs::canonicalize(path) {
        return strip_verbatim(p);
    }
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|d| d.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}

/// On Windows, canonicalize returns `\\?\C:\...`; keep the familiar form.
fn strip_verbatim(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC") => PathBuf::from(rest),
        _ => p,
    }
}
