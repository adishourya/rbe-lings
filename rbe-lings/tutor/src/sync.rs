//! Saves on more than one computer, through a private git repository of the learner's own.
//!
//! `.rbe-saves/sync.git` is a bare repository that holds the slots as they were last synced. At the
//! start and on leaving, rbe fetches, merges and pushes. After a pass it only pushes, in the
//! background, so files never change while someone works on them.
//!
//! The merge compares both sides with their last common version, so it knows who changed what.
//! Steps done on either computer count, and one taken back on either is taken back. If both changed the same exercise, a solved version wins
//! over an unsolved one, and otherwise the one on this computer; the other is kept in
//! `slotN/other-machine/`.

use crate::course::Progress;
use crate::save::SLOTS;
use crate::stats::{Stats, TaskStats};
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const REPO: &str = "sync.git";
const HEAD: &str = "refs/heads/main";
const THEIRS: &str = "refs/remotes/origin/main";
/// How long the network may take while someone waits, and in the background.
const PATIENCE: Duration = Duration::from_secs(10);
const BACKGROUND: Duration = Duration::from_secs(20);
/// Its time is that of the last sync that worked.
const SYNCED: &str = "rbe-synced";

type Files = BTreeMap<String, String>;

#[derive(Clone, Debug, Default, PartialEq)]
struct Slot {
    progress: Progress,
    stats: Stats,
    files: Files,
    solved: Files,
}

impl Slot {
    /// Nothing done and nothing written: a new save, or one that was emptied.
    fn blank(&self) -> bool {
        self.progress.done.is_empty() && self.files.is_empty()
    }
}

/// The slots by number; an empty one is missing.
type Slots = BTreeMap<usize, Slot>;

/// What a sync did.
#[derive(Debug, Default, PartialEq)]
pub struct Report {
    /// Something from another computer was taken over.
    pub received: bool,
    /// Files both sides had changed; one version of each was set aside.
    pub conflicts: Vec<String>,
}

enum Job {
    Fetch,
    /// Commit these slots, saying what happened, and push.
    Send(Slots, String),
    /// Push what's already committed.
    Push,
}

/// What came of a job in the background.
pub enum Answer {
    Fetched(Result<()>),
    Pushed(Result<()>),
}

/// Work on this computer that the repository doesn't have.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Unsent {
    pub steps: usize,
    pub files: usize,
}

impl Unsent {
    pub fn is_empty(&self) -> bool {
        *self == Unsent::default()
    }
}

impl std::fmt::Display for Unsent {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let count = |n: usize, what: &str| match n {
            0 => None,
            1 => Some(format!("1 {what}")),
            n => Some(format!("{n} {what}s")),
        };
        let parts = [
            count(self.steps, "finished step"),
            count(self.files, "changed file"),
        ];
        let parts: Vec<String> = parts.into_iter().flatten().collect();
        f.write_str(&parts.join(", "))
    }
}

pub struct Sync {
    /// `.rbe-saves`
    dir: PathBuf,
    jobs: Sender<Job>,
    answers: Receiver<Answer>,
    pending: usize,
    /// Held as long as this rbe runs: only one window at a time may sync.
    _lock: File,
}

// ───────────────────────── git ─────────────────────────

fn git(repo: &Path) -> Command {
    let mut git = Command::new("git");
    // rbe may itself be started by git (a hook, an alias): that repository isn't ours.
    for var in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        git.env_remove(var);
    }
    git.env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_SSH_COMMAND", "ssh -oBatchMode=yes -oConnectTimeout=8")
        .args(["-c", "core.hooksPath=/dev/null", "--git-dir"])
        .arg(repo)
        .stdin(Stdio::null());
    git
}

fn finished(out: std::process::Output) -> Result<Vec<u8>> {
    if !out.status.success() {
        bail!("git: {}", last_line(&String::from_utf8_lossy(&out.stderr)));
    }
    Ok(out.stdout)
}

fn last_line(text: &str) -> String {
    let lines = || text.lines().map(str::trim).filter(|l| !l.is_empty());
    lines()
        .find(|l| l.starts_with("fatal:") || l.starts_with("ERROR:") || l.starts_with("remote:"))
        .or(lines().next_back())
        .unwrap_or("failed")
        .to_string()
}

fn local(repo: &Path, args: &[&str]) -> Result<Vec<u8>> {
    finished(git(repo).args(args).output().context("starting git")?)
}

/// Runs git with `input`, written from another thread: both pipes are finite.
fn feed(repo: &Path, args: &[&str], input: Vec<u8>) -> Result<Vec<u8>> {
    let mut child = git(repo)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("starting git")?;
    let mut stdin = child.stdin.take().context("no pipe to git")?;
    let writing = std::thread::spawn(move || stdin.write_all(&input));
    let out = child.wait_with_output()?;
    let _ = writing.join();
    finished(out)
}

/// Runs a git command that uses the network, for at most `patience`.
fn network(repo: &Path, args: &[&str], patience: Duration) -> Result<()> {
    // Into a file: a pipe could stay open in a helper process after git itself was stopped.
    let log = repo.join("rbe-network.log");
    let mut child = git(repo)
        .args(args)
        .stdout(Stdio::null())
        .stderr(File::create(&log)?)
        .spawn()
        .context("starting git")?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            if status.success() {
                return Ok(());
            }
            bail!("{}", last_line(&fs::read_to_string(&log)?));
        }
        if start.elapsed() > patience {
            let _ = child.kill();
            let _ = child.wait();
            bail!("no answer in {} seconds", patience.as_secs());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn fetch(repo: &Path) -> Result<()> {
    let all = "+refs/heads/*:refs/remotes/origin/*";
    network(repo, &["fetch", "--quiet", "origin", all], PATIENCE)
}

fn push(repo: &Path, patience: Duration) -> Result<()> {
    let main = format!("{HEAD}:{HEAD}");
    network(repo, &["push", "--quiet", "origin", &main], patience)
}

fn commit_of(repo: &Path, name: &str) -> Option<String> {
    let out = local(repo, &["rev-parse", "--verify", "--quiet", name]).ok()?;
    Some(String::from_utf8(out).ok()?.trim().to_string())
}

fn common(repo: &Path, a: &str, b: &str) -> Option<String> {
    let out = local(repo, &["merge-base", a, b]).ok()?;
    Some(String::from_utf8(out).ok()?.trim().to_string())
}

/// The slots in a commit. An error if it holds anything else: that's not a repository for saves.
fn read_commit(repo: &Path, commit: &str) -> Result<Slots> {
    let list = local(repo, &["ls-tree", "-r", "-z", "--name-only", commit])?;
    let list = String::from_utf8(list).context("a file name isn't text")?;
    let paths: Vec<&str> = list.split('\0').filter(|p| !p.is_empty()).collect();
    if let Some(other) = paths.iter().find(|p| !is_save_path(p)) {
        bail!("the repository holds something that isn't a save ({other})");
    }
    let ask: String = paths.iter().map(|p| format!("{commit}:{p}\n")).collect();
    let out = feed(repo, &["cat-file", "--batch"], ask.into_bytes())?;
    // For every name: "<hash> blob <size>\n<contents>\n".
    let mut rest = out.as_slice();
    let mut tree = Files::new();
    for path in paths {
        let end = rest
            .iter()
            .position(|&b| b == b'\n')
            .context("git stopped")?;
        let head = String::from_utf8_lossy(&rest[..end]);
        let size: usize = head.rsplit(' ').next().unwrap_or("").parse()?;
        let body = rest.get(end + 1..end + 1 + size).context("git stopped")?;
        let text = String::from_utf8(body.to_vec()).with_context(|| format!("{path}: not text"))?;
        tree.insert(path.to_string(), text);
        rest = rest.get(end + 2 + size..).unwrap_or(&[]);
    }
    from_tree(tree)
}

/// Commits the slots on the main branch.
fn commit(repo: &Path, slots: &Slots, parents: &[String], message: &str) -> Result<()> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let mut out = format!(
        "commit {HEAD}\ncommitter rbe <rbe@localhost> {now} +0000\ndata {}\n{message}\n",
        message.len()
    );
    for (i, parent) in parents.iter().enumerate() {
        let word = if i == 0 { "from" } else { "merge" };
        out += &format!("{word} {parent}\n");
    }
    out += "deleteall\n";
    for (path, text) in to_tree(slots)? {
        out += &format!("M 100644 inline {path}\ndata {}\n{text}\n", text.len());
    }
    out += "done\n";
    feed(
        repo,
        &["fast-import", "--quiet", "--done"],
        out.into_bytes(),
    )?;
    Ok(())
}

// ───────────────────────── slots, files and trees ─────────────────────────

/// `slot1/progress.toml`, `slot1/files/exercises/a.rs`, ...: only plain names, never `..`.
fn is_save_path(path: &str) -> bool {
    let plain = Path::new(path)
        .components()
        .all(|c| matches!(c, Component::Normal(_)));
    let mut parts = path.splitn(3, '/');
    let slot = parts.next().and_then(|s| s.strip_prefix("slot"));
    let slot = slot.and_then(|n| n.parse::<usize>().ok());
    let known = match (parts.next(), parts.next()) {
        (Some("progress.toml" | "stats.toml"), None) => true,
        (Some("files" | "solved"), Some(rest)) => !rest.is_empty(),
        _ => false,
    };
    plain && known && slot.is_some_and(|n| (1..=SLOTS).contains(&n)) && !path.contains(['\n', '"'])
}

fn from_tree(tree: Files) -> Result<Slots> {
    let mut slots = Slots::new();
    for (path, text) in tree {
        let mut parts = path.splitn(3, '/');
        let number = parts.next().and_then(|s| s.strip_prefix("slot"));
        let slot = slots
            .entry(number.unwrap_or_default().parse()?)
            .or_default();
        let (kind, rest) = (parts.next(), parts.next().unwrap_or_default());
        let parse = || format!("reading {path}");
        match kind {
            Some("progress.toml") => slot.progress = toml::from_str(&text).with_context(parse)?,
            Some("stats.toml") => slot.stats = toml::from_str(&text).with_context(parse)?,
            Some("files") => drop(slot.files.insert(rest.into(), text)),
            _ => drop(slot.solved.insert(rest.into(), text)),
        }
    }
    Ok(slots)
}

fn to_tree(slots: &Slots) -> Result<Files> {
    let mut tree = Files::new();
    for (n, slot) in slots {
        let progress = toml::to_string(&slot.progress)?;
        tree.insert(format!("slot{n}/progress.toml"), progress);
        tree.insert(format!("slot{n}/stats.toml"), toml::to_string(&slot.stats)?);
        for (kind, files) in [("files", &slot.files), ("solved", &slot.solved)] {
            for (rel, text) in files {
                tree.insert(format!("slot{n}/{kind}/{rel}"), text.clone());
            }
        }
    }
    Ok(tree)
}

fn collect(dir: &Path, prefix: &str, tree: &mut Files) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_str().context("a file name isn't text")?;
        let path = format!("{prefix}/{name}");
        if entry.file_type()?.is_dir() {
            collect(&entry.path(), &path, tree)?;
        } else if !name.ends_with(".tmp") {
            let text = fs::read_to_string(entry.path()).with_context(|| path.clone())?;
            tree.insert(path, text);
        }
    }
    Ok(())
}

/// The slots in `.rbe-saves`.
fn read_dir(dir: &Path) -> Result<Slots> {
    let mut tree = Files::new();
    for n in 1..=SLOTS {
        let slot = dir.join(format!("slot{n}"));
        for name in ["progress.toml", "stats.toml"] {
            if slot.join(name).is_file() {
                let text = fs::read_to_string(slot.join(name))?;
                tree.insert(format!("slot{n}/{name}"), text);
            }
        }
        for kind in ["files", "solved"] {
            collect(&slot.join(kind), &format!("slot{n}/{kind}"), &mut tree)?;
        }
    }
    from_tree(tree)
}

/// Makes the slots in `.rbe-saves` those of `new`. A slot that was emptied elsewhere is moved to
/// `deleted/`, like one that is emptied here.
fn write_dir(dir: &Path, old: &Slots, new: &Slots) -> Result<()> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let mut before = to_tree(old)?;
    for (n, slot) in old {
        if !slot.blank() && new.get(n).is_none_or(Slot::blank) {
            fs::create_dir_all(dir.join("deleted"))?;
            let aside = dir.join("deleted").join(format!("slot{n}-{now}-synced"));
            fs::rename(dir.join(format!("slot{n}")), aside)?;
            before.retain(|path, _| !path.starts_with(&format!("slot{n}/")));
        }
    }
    let after = to_tree(new)?;
    for (path, text) in &after {
        if before.get(path) != Some(text) {
            crate::save::write(&dir.join(path), text)?;
        }
    }
    for path in before.keys().filter(|p| !after.contains_key(*p)) {
        match fs::remove_file(dir.join(path)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
    }
    Ok(())
}

// ───────────────────────── merging ─────────────────────────

/// The side that changed, or `None` if both did, differently.
fn changed<T: PartialEq>(base: T, ours: T, theirs: T) -> Option<T> {
    if theirs == base || theirs == ours {
        Some(ours)
    } else if ours == base {
        Some(theirs)
    } else {
        None
    }
}

/// Merges two maps key by key; `both` settles the keys that both sides changed.
fn merge_maps<V: Clone + PartialEq>(
    base: &BTreeMap<String, V>,
    ours: &BTreeMap<String, V>,
    theirs: &BTreeMap<String, V>,
    mut both: impl FnMut(&str, Option<&V>, &V, &V) -> V,
) -> BTreeMap<String, V> {
    let keys: BTreeSet<&String> = ours.keys().chain(theirs.keys()).collect();
    let mut merged = BTreeMap::new();
    for key in keys {
        let (b, o, t) = (base.get(key), ours.get(key), theirs.get(key));
        let value = match (changed(b, o, t), o, t) {
            (Some(value), ..) => value.cloned(),
            (None, Some(o), Some(t)) => Some(both(key, b, o, t)),
            // Removed on one side, changed on the other: keep it.
            (None, o, t) => o.or(t).cloned(),
        };
        if let Some(value) = value {
            merged.insert(key.clone(), value);
        }
    }
    merged
}

/// A count that both sides may have raised.
fn add_up(base: u32, ours: u32, theirs: u32) -> u32 {
    ours.max(base) + theirs.saturating_sub(base)
}

fn merge_task(base: Option<&TaskStats>, ours: &TaskStats, theirs: &TaskStats) -> TaskStats {
    let newer = if theirs.last_day > ours.last_day {
        theirs
    } else {
        ours
    };
    let best = match (&ours.best, &theirs.best) {
        (Some(o), Some(t)) if t.better_than(o) => Some(t.clone()),
        (o, t) => o.clone().or(t.clone()),
    };
    TaskStats {
        clears: add_up(base.map_or(0, |b| b.clears), ours.clears, theirs.clears),
        best,
        ..newer.clone()
    }
}

/// Steps done on either side. One that a side took back (a chapter started afresh, a page that
/// changed) is no longer done, unless the other side has passed or read it again since.
fn merge_done(base: &Slot, ours: &Slot, theirs: &Slot) -> BTreeSet<String> {
    let clears = |s: &Slot, key: &str| s.stats.tasks.get(key).map_or(0, |t| t.clears);
    let again = |s: &Slot, key: &str| {
        clears(s, key) > clears(base, key) || s.stats.pages.get(key) != base.stats.pages.get(key)
    };
    let (o, t) = (&ours.progress.done, &theirs.progress.done);
    let kept = |key: &&String| {
        !base.progress.done.contains(*key)
            || match (o.contains(*key), t.contains(*key)) {
                (true, true) => true,
                (true, false) => again(ours, key),
                (false, _) => again(theirs, key),
            }
    };
    o.union(t).filter(kept).cloned().collect()
}

fn merge_slot(
    base: Option<&Slot>,
    ours: Option<&Slot>,
    theirs: Option<&Slot>,
    conflicts: &mut Files,
) -> Option<Slot> {
    if let Some(slot) = changed(base, ours, theirs) {
        return slot.cloned();
    }
    let (ours, theirs) = match (ours, theirs) {
        (Some(o), Some(t)) if !o.blank() && !t.blank() => (o, t),
        // A new computer, or a save emptied on one side and used on the other.
        (Some(o), t) if !o.blank() || t.is_none() => return Some(o.clone()),
        (_, t) => return t.cloned(),
    };
    let nothing = Slot::default();
    let base = base.unwrap_or(&nothing);

    let files = merge_maps(&base.files, &ours.files, &theirs.files, |rel, _, o, t| {
        let solved = |slot: &Slot, text: &String| slot.solved.get(rel) == Some(text);
        let (keep, aside) = if solved(theirs, t) && !solved(ours, o) {
            (t, o)
        } else {
            (o, t)
        };
        conflicts.insert(rel.to_string(), aside.clone());
        keep.clone()
    });
    let keep_ours = |_: &str, _: Option<&String>, o: &String, _: &String| o.clone();
    let (b, o, t) = (&base.stats, &ours.stats, &theirs.stats);
    Some(Slot {
        progress: Progress {
            at: changed(&base.progress.at, &ours.progress.at, &theirs.progress.at)
                .unwrap_or(&ours.progress.at)
                .clone(),
            done: merge_done(base, ours, theirs),
        },
        stats: Stats {
            days: &o.days | &t.days,
            updated: &o.updated | &t.updated,
            badges: merge_maps(&b.badges, &o.badges, &t.badges, |_, b, o, t| {
                add_up(b.copied().unwrap_or(0), *o, *t)
            }),
            pages: merge_maps(&b.pages, &o.pages, &t.pages, keep_ours),
            tasks: merge_maps(&b.tasks, &o.tasks, &t.tasks, |_, b, o, t| {
                merge_task(b, o, t)
            }),
        },
        files,
        solved: merge_maps(&base.solved, &ours.solved, &theirs.solved, keep_ours),
    })
}

/// The merged slots, and the versions that lost, by path below `.rbe-saves`.
fn merge(base: &Slots, ours: &Slots, theirs: &Slots) -> (Slots, Files) {
    let (mut merged, mut aside) = (Slots::new(), Files::new());
    for n in 1..=SLOTS {
        let mut conflicts = Files::new();
        let slot = merge_slot(base.get(&n), ours.get(&n), theirs.get(&n), &mut conflicts);
        merged.extend(slot.map(|s| (n, s)));
        aside.extend(
            conflicts
                .into_iter()
                .map(|(rel, text)| (format!("slot{n}/other-machine/{rel}"), text)),
        );
    }
    (merged, aside)
}

// ───────────────────────── syncing ─────────────────────────

fn machine() -> String {
    let name = fs::read_to_string("/etc/hostname").ok().or_else(|| {
        let out = Command::new("hostname").output().ok()?;
        String::from_utf8(out.stdout).ok()
    });
    let name = name.unwrap_or_default().trim().to_string();
    if name.is_empty() { "rbe".into() } else { name }
}

/// Commits what changed here since the last sync, and pushes it.
fn send(repo: &Path, slots: &Slots, what: &str) -> Result<()> {
    let head = commit_of(repo, HEAD);
    let same = match &head {
        Some(head) => read_commit(repo, head)? == *slots,
        None => false,
    };
    if !same {
        let message = format!("{}: {what}", machine());
        commit(repo, slots, head.as_slice(), &message)?;
    }
    push(repo, BACKGROUND)
}

fn mark_synced(repo: &Path) {
    let _ = fs::write(repo.join(SYNCED), "");
}

/// `owner/name` is short for a GitHub repository.
fn address(repo: &str) -> String {
    let short = repo.split('/').count() == 2 && !repo.contains([':', '.', '~']);
    if short {
        format!("https://github.com/{repo}.git")
    } else {
        repo.to_string()
    }
}

/// Whether anyone can read this address: it answers without the learner's git settings and logins.
fn is_public(url: &str) -> bool {
    url.starts_with("http")
        && Command::new("git")
            .args(["ls-remote", url])
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_ASKPASS", "true")
            .env("HOME", "/nonexistent")
            .current_dir(std::env::temp_dir())
            .stdin(Stdio::null())
            .output()
            .is_ok_and(|out| out.status.success())
}

/// Connects the saves in `dir` to a repository. The next start of rbe syncs them.
pub fn set_up(dir: &Path, address_or_name: &str) -> Result<String> {
    let url = address(address_or_name);
    if is_public(&url) {
        bail!("{url} is public: everyone could read your saves. Make it private first");
    }
    let repo = dir.join(REPO);
    let is_new = !repo.exists();
    let connect = || -> Result<()> {
        if is_new {
            fs::create_dir_all(dir)?;
            local(&repo, &["init", "--quiet", "--bare"])?;
            local(&repo, &["symbolic-ref", "HEAD", HEAD])?;
            local(&repo, &["remote", "add", "origin", &url])?;
        }
        let try_it = ["ls-remote", "--quiet", &url];
        network(&repo, &try_it, PATIENCE).with_context(|| format!("can't open {url}"))?;
        local(&repo, &["remote", "set-url", "origin", &url])?;
        Ok(())
    };
    let connected = connect();
    if connected.is_err() && is_new {
        let _ = fs::remove_dir_all(&repo);
    }
    connected.map(|()| url)
}

impl Sync {
    /// `None` if these saves aren't connected to a repository.
    pub fn open(dir: &Path) -> Result<Option<Sync>> {
        let repo = dir.join(REPO);
        if !repo.is_dir() {
            return Ok(None);
        }
        let lock = File::create(dir.join("sync.lock"))?;
        // A program that is just being started shares the lock for a moment: try for a second.
        let start = Instant::now();
        while lock.try_lock().is_err() {
            if start.elapsed() > Duration::from_secs(1) {
                bail!("another rbe window is open, and that one syncs");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let (jobs, todo) = mpsc::channel::<Job>();
        let (done, answers) = mpsc::channel();
        std::thread::spawn(move || {
            for job in todo {
                let answer = match job {
                    Job::Fetch => Answer::Fetched(fetch(&repo)),
                    Job::Send(slots, what) => Answer::Pushed(send(&repo, &slots, &what)),
                    Job::Push => Answer::Pushed(push(&repo, BACKGROUND)),
                };
                if matches!(answer, Answer::Pushed(Ok(()))) {
                    mark_synced(&repo);
                }
                if done.send(answer).is_err() {
                    return;
                }
            }
        });
        Ok(Some(Sync {
            dir: dir.to_path_buf(),
            jobs,
            answers,
            pending: 0,
            _lock: lock,
        }))
    }

    /// Pushes the slots as they are now, in the background.
    pub fn push_soon(&mut self, what: &str) -> Result<()> {
        self.start(Job::Send(read_dir(&self.dir)?, what.to_string()));
        Ok(())
    }

    /// Asks the repository for news, in the background.
    pub fn check_soon(&mut self) {
        self.start(Job::Fetch);
    }

    fn start(&mut self, job: Job) {
        if self.jobs.send(job).is_ok() {
            self.pending += 1;
        }
    }

    /// Something is going on in the background.
    pub fn busy(&self) -> bool {
        self.pending > 0
    }

    /// How long ago everything was last in the repository.
    pub fn last_synced(&self) -> Option<Duration> {
        let file = fs::metadata(self.dir.join(REPO).join(SYNCED)).ok()?;
        file.modified().ok()?.elapsed().ok()
    }

    /// The computer that pushed something this one doesn't have, as of the last check.
    pub fn newer(&self) -> Option<String> {
        let repo = &self.dir.join(REPO);
        let theirs = commit_of(repo, THEIRS)?;
        if let Some(head) = commit_of(repo, HEAD)
            && common(repo, &head, &theirs).as_ref() == Some(&theirs)
        {
            return None;
        }
        let subject = local(repo, &["log", "-1", "--format=%s", &theirs]).ok()?;
        let subject = String::from_utf8_lossy(&subject).into_owned();
        Some(subject.split(':').next().unwrap_or_default().trim().into())
    }

    /// What changed here since the last version that the repository has too.
    pub fn unsent(&self) -> Result<Unsent> {
        let repo = &self.dir.join(REPO);
        let sent = match (commit_of(repo, HEAD), commit_of(repo, THEIRS)) {
            (Some(head), Some(theirs)) => common(repo, &head, &theirs),
            _ => None,
        };
        let sent = sent.map_or(Ok(Slots::new()), |commit| read_commit(repo, &commit))?;
        let ours = read_dir(&self.dir)?;
        let mut unsent = Unsent::default();
        let nothing = Slot::default();
        for n in 1..=SLOTS {
            let (o, s) = (
                ours.get(&n).unwrap_or(&nothing),
                sent.get(&n).unwrap_or(&nothing),
            );
            unsent.steps += o.progress.done.difference(&s.progress.done).count();
            let names: BTreeSet<&String> = o.files.keys().chain(s.files.keys()).collect();
            let changed = names
                .iter()
                .filter(|f| o.files.get(**f) != s.files.get(**f));
            unsent.files += changed.count();
        }
        Ok(unsent)
    }

    /// The answer of a background job that finished since the last call.
    pub fn poll(&mut self) -> Option<Answer> {
        let answer = self.answers.try_recv().ok()?;
        self.pending -= 1;
        Some(answer)
    }

    /// Fetches, merges and pushes, and waits for it. See `merge` for `apply`.
    pub fn run(&mut self, apply: &mut dyn FnMut() -> Result<()>) -> Result<Report> {
        // The background thread uses the same repository.
        while self.pending > 0 {
            let _ = self.answers.recv()?;
            self.pending -= 1;
        }
        let repo = &self.dir.join(REPO);
        fetch(repo)?;
        let (report, unpushed) = self.merge(apply)?;
        if unpushed {
            push(repo, PATIENCE)?;
        }
        mark_synced(repo);
        Ok(report)
    }

    /// After a check: merges, and pushes in the background. Also returns whether it pushes.
    pub fn settle(&mut self, apply: &mut dyn FnMut() -> Result<()>) -> Result<(Report, bool)> {
        let (report, unpushed) = self.merge(apply)?;
        if unpushed {
            self.start(Job::Push);
        } else {
            mark_synced(&self.dir.join(REPO));
        }
        Ok((report, unpushed))
    }

    /// Merges what the last check found, and returns whether there's something to push. Nothing
    /// may go on in the background. The slots must be up to date with the working files; `apply`
    /// is called after they changed, to do the opposite.
    fn merge(&mut self, apply: &mut dyn FnMut() -> Result<()>) -> Result<(Report, bool)> {
        let repo = &self.dir.join(REPO);
        let (head, theirs) = (commit_of(repo, HEAD), commit_of(repo, THEIRS));
        let ours = read_dir(&self.dir)?;
        let read = |commit: &Option<String>| match commit {
            Some(commit) => read_commit(repo, commit),
            None => Ok(Slots::new()),
        };
        let their_slots = read(&theirs)?;
        let base = match (&head, &theirs) {
            (Some(head), Some(theirs)) => common(repo, head, theirs),
            _ => None,
        };
        let (merged, aside) = if theirs.is_none() {
            (ours.clone(), Files::new())
        } else {
            merge(&read(&base)?, &ours, &their_slots)
        };

        let received = merged != ours;
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        for (path, text) in &aside {
            let path = path.replacen("other-machine", &format!("other-machine/{now}"), 1);
            crate::save::write(&self.dir.join(path), text)?;
        }
        if received {
            write_dir(&self.dir, &ours, &merged)?;
            apply()?;
        }

        // Last: if anything above is interrupted, the next sync starts again from the old base.
        if theirs.is_some() && merged == their_slots && (head == base || head.is_none()) {
            let theirs = theirs.as_deref().unwrap_or_default();
            local(repo, &["update-ref", HEAD, theirs])?;
        } else {
            let mut parents: Vec<String> = head.iter().chain(&theirs).cloned().collect();
            if base == theirs || head == theirs {
                parents.truncate(1); // theirs is in our past
            } else if base == head && head.is_some() {
                parents.remove(0); // ours is in their past
            }
            if parents != head.as_slice() || read(&head)? != merged {
                let message = format!("{}: sync", machine());
                commit(repo, &merged, &parents, &message)?;
            }
        }
        let report = Report {
            received,
            conflicts: aside.into_keys().collect(),
        };
        Ok((report, commit_of(repo, HEAD) != theirs))
    }
}

#[cfg(test)]
mod tests;
