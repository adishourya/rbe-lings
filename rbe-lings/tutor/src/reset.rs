//! Resetting an exercise to its original state so the learner can retry it.
//!
//! The original is the version committed in git (`HEAD`), or, outside a git checkout, the
//! snapshot taken the first time the tutor opened the exercise. The learner's current version is
//! always backed up before it is overwritten.

use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SNAPSHOT_DIR: &str = ".rbe-originals";
const BACKUP_DIR: &str = ".rbe-backup";

/// Remember the exercise as first seen, unless a snapshot already exists.
pub fn snapshot(root: &Path, rel: &Path) {
    let snap = root.join(SNAPSHOT_DIR).join(rel);
    if snap.exists() {
        return;
    }
    if let Some(dir) = snap.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::copy(root.join(rel), snap);
}

fn from_git(root: &Path, rel: &Path) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("show")
        .arg(format!("HEAD:./{}", rel.display()))
        .output()
        .ok()?;
    if out.status.success() {
        String::from_utf8(out.stdout).ok()
    } else {
        None
    }
}

pub fn original(root: &Path, rel: &Path) -> Option<String> {
    from_git(root, rel).or_else(|| fs::read_to_string(root.join(SNAPSHOT_DIR).join(rel)).ok())
}

/// Restore the original exercise. Returns where the learner's version was backed up, or `None`
/// if it already was the original.
pub fn reset(root: &Path, rel: &Path) -> Result<Option<PathBuf>> {
    let Some(original) = original(root, rel) else {
        bail!(
            "no original version of {} found (not in git, no snapshot)",
            rel.display()
        );
    };
    let file = root.join(rel);
    let current = fs::read_to_string(&file).unwrap_or_default();
    if current == original {
        return Ok(None);
    }
    let backup = root.join(BACKUP_DIR).join(rel);
    fs::create_dir_all(backup.parent().context("backup path has no parent")?)?;
    fs::write(&backup, &current).with_context(|| format!("backing up to {}", backup.display()))?;
    fs::write(&file, original).with_context(|| format!("writing {}", file.display()))?;
    Ok(Some(
        backup.strip_prefix(root).unwrap_or(&backup).to_path_buf(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_restores_the_snapshot_and_backs_up() {
        // A temp dir outside any git checkout, so the snapshot is the original.
        let root = std::env::temp_dir().join(format!("rbe-reset-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let rel = Path::new("exercises/00_x/x1.rs");
        fs::create_dir_all(root.join("exercises/00_x")).unwrap();
        fs::write(root.join(rel), "original").unwrap();

        snapshot(&root, rel);
        fs::write(root.join(rel), "my attempt").unwrap();
        snapshot(&root, rel); // must not overwrite the first snapshot

        let backup = reset(&root, rel).unwrap().expect("file differed");
        assert_eq!(fs::read_to_string(root.join(rel)).unwrap(), "original");
        assert_eq!(
            fs::read_to_string(root.join(&backup)).unwrap(),
            "my attempt"
        );
        assert_eq!(reset(&root, rel).unwrap(), None, "already original");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn git_head_is_preferred() {
        // This crate lives in a git checkout; its committed Cargo.toml manifest may not exist
        // yet, so only check that a tracked file of the RBE book resolves.
        let book_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = original(&book_root, Path::new("src/SUMMARY.md"));
        assert!(text.is_some_and(|t| t.contains("Hello World")));
    }
}
