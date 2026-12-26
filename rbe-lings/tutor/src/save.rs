//! Save slots: several independent runs through the course, on this computer only.
//!
//! The learner always works on the ordinary files in `exercises/` and `capstone/`. A slot is a
//! copy of what they changed, plus their progress and stats:
//!
//! ```text
//! .rbe-saves/              git-ignored, also by a .gitignore of its own
//!   active.toml            which slot the working files belong to
//!   slot1/progress.toml    steps done
//!   slot1/stats.toml       times, tries, badges
//!   slot1/files/...        every exercise file that differs from the original
//!   slot1/solved/...       each exercise as it was when it last passed
//!   slot1/replaced/...     a saved file whose working copy went back to the original
//!   deleted/...            deleted slots, in case it was a mistake
//! ```
//!
//! Nothing is ever overwritten without being saved first. Switching writes down where it is going
//! before it touches a file, so if it's interrupted, the next start finishes the job.

use crate::course::Progress;
use crate::reset;
use crate::stats::Stats;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const SLOTS: usize = 3;
pub const DIR: &str = ".rbe-saves";

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Active {
    slot: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    switching_to: Option<usize>,
}

pub struct Saves {
    root: PathBuf,
    dir: PathBuf,
    /// The live progress file, `.rbe-progress.toml`.
    progress_file: PathBuf,
    /// Every file a learner edits, relative to `root`.
    files: Vec<PathBuf>,
    originals: HashMap<PathBuf, String>,
    pub active: usize,
}

/// Writes through a temporary file, so a crash can't leave half a file behind.
pub(crate) fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let tmp = path.with_file_name(name);
    fs::write(&tmp, text).with_context(|| format!("writing {}", tmp.display()))?;
    fs::rename(&tmp, path).with_context(|| format!("writing {}", path.display()))
}

/// Reads a TOML file: the default if it isn't there, an error if it can't be understood.
fn read_toml<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).with_context(|| format!("reading {}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

fn seconds_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Saves {
    /// Opens the saves of the course at `root`. The first time, the work already there becomes
    /// slot 1.
    pub fn open(root: &Path, progress_file: &Path, files: Vec<PathBuf>) -> Result<Saves> {
        let mut saves = Saves {
            root: root.to_path_buf(),
            dir: root.join(DIR),
            progress_file: progress_file.to_path_buf(),
            originals: HashMap::new(),
            files,
            active: 1,
        };
        fs::create_dir_all(&saves.dir)?;
        write(&saves.dir.join(".gitignore"), "*\n")?;
        saves.load_originals();
        match fs::read_to_string(saves.active_file()) {
            Ok(text) => {
                let active: Active = toml::from_str(&text).context("reading active.toml")?;
                saves.active = active.slot;
                if let Some(to) = active.switching_to {
                    saves.apply(to)?;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let progress: Progress = read_toml(progress_file)?;
                saves.store(&progress, &saves.stats(1)?)?;
                saves.keep_solved(&saves.files)?;
                saves.set_active(1, None)?;
            }
            Err(e) => return Err(e).context("reading active.toml"),
        }
        Ok(saves)
    }

    fn active_file(&self) -> PathBuf {
        self.dir.join("active.toml")
    }

    fn slot_dir(&self, slot: usize) -> PathBuf {
        self.dir.join(format!("slot{slot}"))
    }

    fn set_active(&self, slot: usize, switching_to: Option<usize>) -> Result<()> {
        let active = Active { slot, switching_to };
        write(&self.active_file(), &toml::to_string(&active)?)
    }

    fn load_originals(&mut self) {
        self.originals = reset::originals(&self.root, &self.files);
    }

    pub fn stats(&self, slot: usize) -> Result<Stats> {
        read_toml(&self.slot_dir(slot).join("stats.toml"))
    }

    /// A slot's progress and stats, or `None` if the slot is empty.
    pub fn slot(&self, slot: usize) -> Option<(Progress, Stats)> {
        let file = self.slot_dir(slot).join("progress.toml");
        if !file.is_file() {
            return None;
        }
        Some((read_toml(&file).ok()?, self.stats(slot).ok()?))
    }

    /// Where resets of the active slot put the replaced version.
    pub fn backup_dir(&self) -> PathBuf {
        self.slot_dir(self.active).join("backup")
    }

    /// Saves the working files, progress and stats to the active slot.
    pub fn sync(&self, progress: &Progress, stats: &Stats) -> Result<()> {
        // Another rbe may have switched slots: the working files are then no longer ours.
        let active: Active = toml::from_str(
            &fs::read_to_string(self.active_file()).context("reading active.toml")?,
        )?;
        if active.slot != self.active || active.switching_to.is_some() {
            bail!("another rbe window opened a different save. Close this one");
        }
        self.store(progress, stats)
    }

    fn store(&self, progress: &Progress, stats: &Stats) -> Result<()> {
        let slot = self.slot_dir(self.active);
        for rel in &self.files {
            // An unreadable file is no reason to forget what was saved of it.
            let Ok(text) = fs::read_to_string(self.root.join(rel)) else {
                continue;
            };
            let saved = slot.join("files").join(rel);
            if self.originals.get(rel) != Some(&text) {
                if fs::read_to_string(&saved).ok().as_ref() != Some(&text) {
                    write(&saved, &text)?;
                }
            } else if saved.is_file() {
                let aside = slot.join("replaced").join(rel);
                fs::create_dir_all(aside.parent().context("path has no parent")?)?;
                fs::rename(&saved, &aside)?;
            }
        }
        write(&slot.join("stats.toml"), &toml::to_string(stats)?)?;
        write(&slot.join("progress.toml"), &toml::to_string(progress)?)
    }

    /// Keeps these files as "solved", if they were changed at all.
    pub fn keep_solved(&self, files: &[PathBuf]) -> Result<()> {
        for rel in files {
            if let Ok(text) = fs::read_to_string(self.root.join(rel))
                && self.originals.get(rel) != Some(&text)
            {
                write(&self.slot_dir(self.active).join("solved").join(rel), &text)?;
            }
        }
        Ok(())
    }

    /// Saves the active slot, then opens `to`. An empty slot starts the course from the beginning.
    pub fn switch(&mut self, to: usize, progress: &Progress, stats: &Stats) -> Result<()> {
        self.sync(progress, stats)?;
        self.set_active(self.active, Some(to))?;
        self.apply(to)
    }

    /// Makes the working files and the live progress those of slot `to`.
    fn apply(&mut self, to: usize) -> Result<()> {
        self.load_originals();
        let slot = self.slot_dir(to);
        for rel in &self.files {
            let saved = slot.join("files").join(rel);
            let text = if saved.is_file() {
                fs::read_to_string(&saved)
                    .with_context(|| format!("reading {}", saved.display()))?
            } else if let Some(original) = self.originals.get(rel) {
                original.clone()
            } else {
                continue;
            };
            let file = self.root.join(rel);
            if fs::read_to_string(&file).ok().as_ref() != Some(&text) {
                write(&file, &text)?;
            }
        }
        let progress: Progress = read_toml(&slot.join("progress.toml"))?;
        let text = toml::to_string(&progress)?;
        write(&slot.join("progress.toml"), &text)?;
        write(&self.progress_file, &text)?;
        self.set_active(to, None)?;
        self.active = to;
        Ok(())
    }

    /// After a sync changed the slots: opens the active one again.
    pub fn reopen(&mut self) -> Result<()> {
        self.apply(self.active)
    }

    /// Empties a slot. It's moved aside, not erased; returns where to.
    pub fn delete(&mut self, slot: usize, progress: &Progress, stats: &Stats) -> Result<PathBuf> {
        if slot == self.active {
            self.sync(progress, stats)?;
        }
        let mut aside = self
            .dir
            .join("deleted")
            .join(format!("slot{slot}-{}", seconds_now()));
        while aside.exists() {
            aside.set_extension("again");
        }
        fs::create_dir_all(self.dir.join("deleted"))?;
        if slot == self.active {
            self.set_active(slot, Some(slot))?;
        }
        fs::rename(self.slot_dir(slot), &aside)?;
        if slot == self.active {
            self.apply(slot)?;
        }
        Ok(aside.strip_prefix(&self.root).unwrap_or(&aside).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "exercises/a.rs";
    const B: &str = "exercises/b.rs";

    struct Course(PathBuf);

    impl Drop for Course {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    impl Course {
        /// A course outside any git checkout, with two untouched exercises.
        fn new(name: &str) -> Course {
            let root = std::env::temp_dir().join(format!("rbe-save-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            let c = Course(root);
            c.put(A, "original a");
            c.put(B, "original b");
            for f in [A, B] {
                reset::snapshot(&c.0, Path::new(f));
            }
            c
        }
        fn put(&self, rel: &str, text: &str) {
            write(&self.0.join(rel), text).unwrap();
        }
        fn get(&self, rel: &str) -> String {
            fs::read_to_string(self.0.join(rel)).unwrap()
        }
        fn open(&self) -> Saves {
            let progress = self.0.join("progress.toml");
            Saves::open(&self.0, &progress, vec![A.into(), B.into()]).unwrap()
        }
    }

    fn done(keys: &[&str]) -> Progress {
        Progress {
            at: None,
            done: keys.iter().map(|k| k.to_string()).collect(),
        }
    }

    #[test]
    fn existing_work_becomes_slot_1() {
        let c = Course::new("migrate");
        c.put(A, "my a");
        c.put("progress.toml", &toml::to_string(&done(&["a"])).unwrap());
        let saves = c.open();
        assert_eq!(saves.active, 1);
        assert_eq!(saves.slot(1).unwrap().0.done, done(&["a"]).done);
        assert_eq!(c.get(".rbe-saves/slot1/files/exercises/a.rs"), "my a");
        assert_eq!(c.get(".rbe-saves/slot1/solved/exercises/a.rs"), "my a");
        assert!(!c.0.join(".rbe-saves/slot1/files/exercises/b.rs").exists());
        assert_eq!(c.get(A), "my a", "the working file is untouched");
        assert!(saves.slot(2).is_none());
    }

    #[test]
    fn slots_are_independent() {
        let c = Course::new("switch");
        c.put(A, "first a");
        let mut saves = c.open();
        let stats = Stats::default();
        saves.switch(2, &done(&["a"]), &stats).unwrap();
        assert_eq!((c.get(A), saves.active), ("original a".into(), 2));
        assert!(saves.slot(2).unwrap().0.done.is_empty());
        c.put(B, "second b");
        saves.switch(1, &done(&[]), &stats).unwrap();
        assert_eq!(
            (c.get(A), c.get(B)),
            ("first a".into(), "original b".into())
        );
        assert_eq!(saves.slot(1).unwrap().0.done, done(&["a"]).done);
        saves.switch(2, &done(&["a"]), &stats).unwrap();
        assert_eq!(
            (c.get(A), c.get(B)),
            ("original a".into(), "second b".into())
        );
    }

    #[test]
    fn an_interrupted_switch_is_finished_at_the_next_start() {
        let c = Course::new("crash");
        c.put(A, "first a");
        c.put(B, "first b");
        let saves = c.open();
        saves.set_active(1, Some(2)).unwrap();
        c.put(A, "original a"); // the switch got this far
        let mut saves = c.open();
        assert_eq!((saves.active, c.get(B)), (2, "original b".into()));
        saves.switch(1, &done(&[]), &Stats::default()).unwrap();
        assert_eq!((c.get(A), c.get(B)), ("first a".into(), "first b".into()));
    }

    #[test]
    fn a_second_window_cannot_mix_two_slots() {
        let c = Course::new("windows");
        c.put(A, "first a");
        let old_window = c.open();
        let mut saves = c.open();
        saves.switch(2, &done(&[]), &Stats::default()).unwrap();
        assert!(old_window.sync(&done(&[]), &Stats::default()).is_err());
        assert_eq!(c.get(".rbe-saves/slot1/files/exercises/a.rs"), "first a");
    }

    #[test]
    fn deleting_keeps_a_copy_and_starts_afresh() {
        let c = Course::new("delete");
        c.put(A, "first a");
        let mut saves = c.open();
        let aside = saves.delete(1, &done(&["a"]), &Stats::default()).unwrap();
        assert_eq!(c.get(A), "original a");
        assert!(saves.slot(1).unwrap().0.done.is_empty());
        let kept = c.0.join(aside).join("files").join(A);
        assert_eq!(fs::read_to_string(kept).unwrap(), "first a");
    }

    #[test]
    fn files_put_back_outside_rbe_are_not_lost() {
        let c = Course::new("checkout");
        c.put(A, "first a");
        let saves = c.open();
        c.put(A, "original a"); // e.g. `git checkout .`
        saves.sync(&done(&[]), &Stats::default()).unwrap();
        assert_eq!(c.get(".rbe-saves/slot1/replaced/exercises/a.rs"), "first a");
    }
}
