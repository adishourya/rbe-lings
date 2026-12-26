use super::*;

const A: &str = "exercises/a.rs";

/// A shared repository and any number of computers, in a throwaway folder.
struct World(PathBuf);

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl World {
    fn new(name: &str) -> World {
        let top = std::env::temp_dir().join(format!("rbe-sync-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&top);
        fs::create_dir_all(&top).unwrap();
        local(&top.join("shared.git"), &["init", "--quiet", "--bare"]).unwrap();
        World(top)
    }
    fn shared(&self) -> PathBuf {
        self.0.join("shared.git")
    }
    /// A computer whose saves are connected, with its slot 1.
    fn computer(&self, name: &str, slot: &Slot) -> PathBuf {
        let dir = self.0.join(name);
        set_up(&dir, self.shared().to_str().unwrap()).unwrap();
        put(&dir, slot);
        dir
    }
}

fn put(dir: &Path, slot: &Slot) {
    let old = read_dir(dir).unwrap();
    write_dir(dir, &old, &Slots::from([(1, slot.clone())])).unwrap();
}

fn get(dir: &Path) -> Slot {
    read_dir(dir).unwrap().remove(&1).unwrap_or_default()
}

fn sync(dir: &Path) -> Report {
    Sync::open(dir)
        .unwrap()
        .unwrap()
        .run(&mut || Ok(()))
        .unwrap()
}

fn slot(done: &[&str], a: Option<&str>) -> Slot {
    Slot {
        progress: Progress {
            at: done.last().map(|d| d.to_string()),
            done: done.iter().map(|d| d.to_string()).collect(),
        },
        files: a.iter().map(|t| (A.into(), t.to_string())).collect(),
        ..Slot::default()
    }
}

#[test]
fn a_new_computer_gets_everything() {
    let w = World::new("new");
    let first = w.computer("first", &slot(&["one", "two"], Some("mine")));
    assert!(!sync(&first).received);
    let second = w.computer("second", &Slot::default());
    assert!(sync(&second).received);
    assert_eq!(get(&second), get(&first));
    assert_eq!(sync(&second), Report::default(), "nothing more to do");
    assert_eq!(sync(&first), Report::default());
}

#[test]
fn work_travels_back_and_forth() {
    let w = World::new("turns");
    let first = w.computer("first", &slot(&["one"], Some("half")));
    sync(&first);
    let second = w.computer("second", &Slot::default());
    sync(&second);
    put(&second, &slot(&["one", "two"], Some("whole")));
    sync(&second);
    assert!(sync(&first).conflicts.is_empty());
    assert_eq!(get(&first), slot(&["one", "two"], Some("whole")));
    // A reset exercise is a change like any other.
    put(&first, &slot(&["one", "two"], None));
    sync(&first);
    sync(&second);
    assert_eq!(get(&second).files, Files::new());
}

#[test]
fn both_changed_while_apart() {
    let w = World::new("apart");
    let mut start = slot(&["one"], Some("half"));
    start.stats.badges.insert("no-hint".into(), 1);
    let first = w.computer("first", &start);
    sync(&first);
    let second = w.computer("second", &Slot::default());
    sync(&second);

    let mut ours = slot(&["one", "two"], Some("other half"));
    ours.stats.badges.insert("no-hint".into(), 2);
    ours.files
        .insert("exercises/b.rs".into(), "only here".into());
    put(&first, &ours);
    let mut theirs = slot(&["one", "three"], Some("solved"));
    theirs.stats.badges.insert("no-hint".into(), 3);
    theirs.solved.insert(A.into(), "solved".into());
    put(&second, &theirs);
    sync(&second);

    let report = sync(&first);
    let merged = get(&first);
    assert_eq!(
        merged.progress.done,
        slot(&["one", "two", "three"], None).progress.done
    );
    assert_eq!(merged.stats.badges["no-hint"], 4);
    assert_eq!(merged.files[A], "solved", "a solved version wins");
    assert_eq!(merged.files["exercises/b.rs"], "only here");
    assert_eq!(report.conflicts, ["slot1/other-machine/exercises/a.rs"]);
    let mut kept = Files::new();
    collect(&first.join("slot1/other-machine"), "kept", &mut kept).unwrap();
    assert_eq!(kept.into_values().collect::<Vec<_>>(), ["other half"]);
    sync(&second);
    assert_eq!(get(&second), merged, "both end up the same");
}

/// A chapter started afresh here must not come back as done, only because the other computer did
/// something else meanwhile.
#[test]
fn steps_taken_back_stay_taken_back() {
    let base = slot(&["one", "page", "two", "three"], None);
    let mut afresh = slot(&["one"], None);
    let mut other = base.clone();
    other.progress.done.insert("four".into());
    let merged = |a: &Slot, b: &Slot| {
        let slot = merge_slot(Some(&base), Some(a), Some(b), &mut Files::new()).unwrap();
        slot.progress.done.into_iter().collect::<Vec<_>>()
    };
    assert_eq!(merged(&afresh, &other), ["four", "one"]);
    assert_eq!(merged(&other, &afresh), ["four", "one"]);

    // Passed or read again over there: that counts. And so does what was new here.
    other.stats.tasks.entry("two".into()).or_default().clears = 1;
    other.stats.pages.insert("page".into(), "new".into());
    afresh.progress.done.insert("five".into());
    assert_eq!(
        merged(&afresh, &other),
        ["five", "four", "one", "page", "two"]
    );
    assert_eq!(
        merged(&other, &afresh),
        ["five", "four", "one", "page", "two"]
    );
}

#[test]
fn unrelated_saves_are_combined() {
    let w = World::new("unrelated");
    let first = w.computer("first", &slot(&["one"], Some("mine")));
    sync(&first);
    let second = w.computer("second", &slot(&["two"], None));
    assert!(sync(&second).received);
    assert_eq!(get(&second).progress.done.len(), 2);
    assert_eq!(get(&second).files[A], "mine");
}

#[test]
fn an_interrupted_sync_loses_nothing() {
    let w = World::new("interrupted");
    let first = w.computer("first", &slot(&["one"], Some("old")));
    sync(&first);
    let second = w.computer("second", &Slot::default());
    sync(&second);
    put(&second, &slot(&["one", "two"], Some("new")));
    sync(&second);
    let stopped = Sync::open(&first)
        .unwrap()
        .unwrap()
        .run(&mut || bail!("power cut"));
    assert!(stopped.is_err());
    // The next start first saves the working files, which are still the old ones.
    put(&first, &slot(&["one"], Some("old")));
    sync(&first);
    assert_eq!(get(&first).files[A], "new");
}

#[test]
fn an_emptied_save_is_emptied_everywhere_but_kept_aside() {
    let w = World::new("emptied");
    let first = w.computer("first", &slot(&["one"], Some("mine")));
    sync(&first);
    let second = w.computer("second", &Slot::default());
    sync(&second);
    put(&first, &Slot::default());
    sync(&first);
    sync(&second);
    assert!(get(&second).blank());
    let mut kept = Files::new();
    collect(&second.join("deleted"), "deleted", &mut kept).unwrap();
    assert!(kept.values().any(|text| text == "mine"));
}

#[test]
fn a_pass_is_pushed_in_the_background_even_if_another_computer_was_first() {
    let w = World::new("background");
    let first = w.computer("first", &slot(&["one"], None));
    sync(&first);
    let second = w.computer("second", &Slot::default());
    sync(&second);
    let push = |dir: &Path, done: &[&str]| {
        put(dir, &slot(done, None));
        let mut sync = Sync::open(dir).unwrap().unwrap();
        sync.push_soon("passed").unwrap();
        let result = loop {
            if let Some(Answer::Pushed(result)) = sync.poll() {
                break result;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        (sync, result)
    };
    assert!(push(&second, &["one", "two"]).1.is_ok());
    let (mut window, rejected) = push(&first, &["one", "three"]);
    assert!(
        rejected.is_err(),
        "the other computer's work is never overwritten"
    );
    assert!(
        window.run(&mut || Ok(())).unwrap().received,
        "leaving settles it"
    );
    assert_eq!(get(&first).progress.done.len(), 3);
    drop(window);
    sync(&second);
    assert_eq!(get(&second).progress.done.len(), 3);
}

#[test]
fn offline_changes_nothing_here() {
    let w = World::new("offline");
    let first = w.computer("first", &slot(&["one"], Some("mine")));
    sync(&first);
    fs::rename(w.shared(), w.0.join("unplugged")).unwrap();
    put(&first, &slot(&["one", "two"], Some("more")));
    assert!(
        Sync::open(&first)
            .unwrap()
            .unwrap()
            .run(&mut || Ok(()))
            .is_err()
    );
    assert_eq!(get(&first), slot(&["one", "two"], Some("more")));
    fs::rename(w.0.join("unplugged"), w.shared()).unwrap();
    sync(&first);
    let second = w.computer("second", &Slot::default());
    sync(&second);
    assert_eq!(get(&second).files[A], "more");
}

#[test]
fn a_repository_with_something_else_is_refused() {
    let w = World::new("foreign");
    let input = "commit refs/heads/main\ncommitter x <x@x> 1 +0000\ndata 1\nx\nM 100644 inline src/main.rs\ndata 1\nx\n";
    feed(&w.shared(), &["fast-import", "--quiet"], input.into()).unwrap();
    let before = commit_of(&w.shared(), HEAD);
    let first = w.computer("first", &slot(&["one"], None));
    let result = Sync::open(&first).unwrap().unwrap().run(&mut || Ok(()));
    assert!(format!("{:#}", result.unwrap_err()).contains("isn't a save"));
    assert_eq!(commit_of(&w.shared(), HEAD), before);
}

#[test]
fn only_one_window_syncs() {
    let w = World::new("lock");
    let first = w.computer("first", &Slot::default());
    let window = Sync::open(&first).unwrap();
    assert!(Sync::open(&first).is_err());
    drop(window);
    assert!(Sync::open(&first).is_ok());
}

#[test]
fn save_paths() {
    for good in ["slot1/progress.toml", "slot3/files/exercises/a.rs"] {
        assert!(is_save_path(good), "{good}");
    }
    for bad in [
        "slot4/progress.toml",
        "slot1/files/../../../.bashrc",
        "slot1/active.toml",
        "slot1/files/",
        "README.md",
    ] {
        assert!(!is_save_path(bad), "{bad}");
    }
    assert_eq!(address("me/saves"), "https://github.com/me/saves.git");
    assert_eq!(address("git@host:me/saves.git"), "git@host:me/saves.git");
}

#[test]
fn what_is_unsent_and_who_is_ahead() {
    let w = World::new("status");
    let first = w.computer("first", &slot(&["one"], Some("mine")));
    let mut window = Sync::open(&first).unwrap().unwrap();
    assert_eq!(
        window.unsent().unwrap().to_string(),
        "1 finished step, 1 changed file"
    );
    window.run(&mut || Ok(())).unwrap();
    assert!(window.unsent().unwrap().is_empty() && window.last_synced().is_some());
    put(&first, &slot(&["one", "two", "three"], Some("mine")));
    assert_eq!(window.unsent().unwrap().to_string(), "2 finished steps");
    assert_eq!(window.newer(), None);

    let second = w.computer("second", &slot(&["four"], None));
    sync(&second);
    fetch(&first.join(REPO)).unwrap();
    assert_eq!(window.newer(), Some(machine()));
    let (report, push) = window.settle(&mut || Ok(())).unwrap();
    assert!(report.received && push);
    assert_eq!(window.newer(), None);
}
