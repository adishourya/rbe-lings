//! The whole app, by keys and screens, on a throwaway copy of the course.

use super::syncing::Upload;
use super::tests_support::{render, step};
use super::*;
use crate::course::Step;
use ratatui::crossterm::event::{KeyEvent, KeyModifiers};
use std::path::Path;

/// A copy of the course, removed when the test ends.
pub(crate) struct Copy(PathBuf);

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &to.join(entry.file_name()));
        } else {
            std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

/// Does what appendix/README.md says, so the tests also cover pages of the book, optional chapters,
/// and that the appendix still fits the course.
fn put_appendix_back(from: &Path, root: &Path) {
    for dir in ["exercises", "solutions", "lessons", "notes"] {
        copy_dir(&from.join(dir), &root.join(dir));
    }
    let read = |f: PathBuf| std::fs::read_to_string(f).unwrap();
    for f in ["course.toml", "info.toml"] {
        let both = read(root.join(f)) + "\n" + &read(from.join(f));
        std::fs::write(root.join(f), both).unwrap();
    }
    let bins = format!("bin = [\n{}", read(from.join("bins.txt")));
    let cargo = read(root.join("Cargo.toml")).replacen("bin = [\n", &bins, 1);
    std::fs::write(root.join("Cargo.toml"), cargo).unwrap();
}

impl Copy {
    pub(crate) fn root(&self) -> PathBuf {
        self.0.join("rbe-lings")
    }

    pub(crate) fn new(name: &str) -> Copy {
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let top = std::env::temp_dir().join(format!("rbe-app-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        let root = top.join("rbe-lings");
        copy_dir(&here.join("../src"), &top.join("src"));
        for dir in [
            "exercises",
            "solutions",
            "checks",
            "lessons",
            "capstone/milestones",
        ] {
            copy_dir(&here.join(dir), &root.join(dir));
        }
        let course = Course::load(&here).unwrap();
        for s in &course.steps {
            if let StepKind::Task(t) = &s.kind {
                for f in t.files.iter().chain(&t.solutions) {
                    std::fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
                    std::fs::copy(here.join(f), root.join(f)).unwrap();
                }
            }
        }
        for f in [
            "course.toml",
            "info.toml",
            "Cargo.toml",
            "Cargo.lock",
            "rust-toolchain.toml",
        ] {
            std::fs::copy(here.join(f), root.join(f)).unwrap();
        }
        put_appendix_back(&here.join("appendix"), &root);
        Copy(top)
    }

    pub(super) fn open(&self) -> App {
        let mut app = App::new(Course::load(&self.root()).unwrap());
        app.open_saves();
        app.show_title();
        assert!(app.saves.is_some(), "{:?}", app.message);
        app
    }
}

fn key(app: &mut App, code: KeyCode) {
    app.on_key(KeyEvent::new(code, KeyModifiers::NONE));
}

fn text(app: &mut App) -> String {
    let buf = render(app, 110, 36);
    let row = |y| (0..110).map(|x| buf[(x, y)].symbol()).collect::<String>();
    (0..36).map(row).collect::<Vec<_>>().join("\n")
}

pub(super) fn choose(app: &mut App, entry: Entry) {
    app.title_row = app.title_entries.iter().position(|e| *e == entry).unwrap();
    key(app, KeyCode::Enter);
}

/// As if a submit of the current exercise came back.
fn result(app: &mut App, ok: bool) {
    let (tx, rx) = mpsc::channel();
    let output = if ok {
        "test result: ok".into()
    } else {
        "error[E0382]: borrow of moved value: `s`\n".into()
    };
    tx.send(CheckResult {
        ok,
        output,
        clippy_clean: ok,
    })
    .unwrap();
    app.checking = Some(rx);
    app.tick();
}

pub(super) fn older_progress(copy: &Copy, at: &str) {
    let course = Course::load(&copy.root()).unwrap();
    let last = course.steps.iter().position(|s| s.key() == at).unwrap();
    let progress = Progress {
        at: Some(at.into()),
        done: course.steps[..last].iter().map(Step::key).collect(),
    };
    progress.save(&course.progress_file).unwrap();
}

#[test]
fn an_older_save_moves_in_and_changed_pages_are_unread() {
    let copy = Copy::new("older");
    older_progress(&copy, "exercise:enums1");
    let mut app = copy.open();
    let enums = step(&app, "exercise:enums1");
    assert_eq!(app.idx, enums, "still where they were");
    assert!(!app.locked(enums), "nothing locked again");
    assert!(app.is_done(step(&app, "exercise:structs1")));

    let page = step(&app, "read:custom_types/structs.md");
    assert!(!app.is_done(page), "it has notes now");
    assert!(app.stats.updated.contains("read:custom_types/structs.md"));
    let plain = (0..enums)
        .find(|&i| matches!(&app.course.steps[i].kind, StepKind::Read { note: None, .. }));
    assert!(
        app.is_done(plain.unwrap()),
        "pages without changes stay read"
    );
    assert!(text(&mut app).contains("NEW"));

    // Reading it again settles it, also after a restart...
    app.screen = Screen::Step;
    app.enter(page);
    render(&mut app, 110, 36);
    key(&mut app, KeyCode::Char('G'));
    render(&mut app, 110, 36);
    key(&mut app, KeyCode::Char('n'));
    app.quit();
    let app = copy.open();
    assert!(app.is_done(page));
    assert!(!app.stats.updated.contains("read:custom_types/structs.md"));

    // ...until its text changes.
    let StepKind::Read { file, .. } = &app.course.steps[page].kind else {
        unreachable!()
    };
    let old = std::fs::read_to_string(file).unwrap();
    std::fs::write(file, old + "\nA new paragraph.\n").unwrap();
    assert!(!copy.open().is_done(page));
}

#[test]
fn results_count_tries_and_survive_a_restart() {
    let copy = Copy::new("results");
    older_progress(&copy, "exercise:hello1");
    let mut app = copy.open();
    choose(&mut app, Entry::Continue);
    let hello = step(&app, "exercise:hello1");
    assert_eq!(app.idx, hello);
    result(&mut app, false);
    assert!(app.message.as_ref().unwrap().0.contains("error[E0382]"));
    assert!(app.results.is_none());
    app.quit();

    let mut app = copy.open();
    choose(&mut app, Entry::Continue);
    assert_eq!(app.fails(), 1, "tries are remembered");
    key(&mut app, KeyCode::Char('h'));
    app.count(Duration::from_millis(61_500));
    app.count(Duration::from_millis(600));
    let file = app.exercise_file().unwrap();
    std::fs::write(&file, "fn main() { println!(\"mine\"); }").unwrap();
    result(&mut app, true);
    let a = &app.results.as_ref().unwrap().cleared.attempt;
    assert_eq!((a.fails, a.seconds, a.hint, a.stars()), (1, 62, true, 3));
    app.results.as_mut().unwrap().since -= Duration::from_secs(10);
    let shown = text(&mut app);
    for part in [
        "1 min 2 s",
        "failed submits   1",
        "the hint",
        "★   ★   ★",
        "Clippy approves",
    ] {
        assert!(shown.contains(part), "{part} missing in\n{shown}");
    }
    // Enter moves on; the solution is in the save.
    key(&mut app, KeyCode::Enter);
    assert_ne!(app.idx, hello);
    let solved = copy
        .root()
        .join(".rbe-saves/slot1/solved/exercises/00_hello/hello1.rs");
    assert!(std::fs::read_to_string(solved).unwrap().contains("mine"));

    // Submitting a solved exercise again isn't a new pass.
    app.enter(hello);
    result(&mut app, true);
    assert!(app.results.is_none());
    // Resetting it starts one.
    key(&mut app, KeyCode::Char('r'));
    key(&mut app, KeyCode::Char('r'));
    result(&mut app, true);
    let r = app.results.as_ref().unwrap();
    assert!(r.cleared.previous_best.is_some() && r.cleared.is_best);
    assert_eq!(r.xp, 0, "no XP twice for the same stars");
}

#[test]
fn a_save_outlives_steps_taken_out_of_the_course() {
    let copy = Copy::new("taken-out");
    older_progress(&copy, "exercise:hello1");
    let mut app = copy.open();
    choose(&mut app, Entry::Continue);
    let hello = app.exercise_file().unwrap();
    std::fs::write(&hello, "// my answer\n").unwrap();
    result(&mut app, true);
    app.quit();
    let done = app.progress.done.clone();
    assert!(done.contains("exercise:hello1"));

    // The appendix goes, with the exercise they were on.
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for f in ["course.toml", "info.toml", "Cargo.toml"] {
        std::fs::copy(here.join(f), copy.root().join(f)).unwrap();
    }
    std::fs::remove_dir_all(hello.parent().unwrap()).unwrap();
    let mut app = copy.open();
    choose(&mut app, Entry::Continue);
    assert!(
        app.course
            .steps
            .iter()
            .all(|s| s.key() != "exercise:hello1")
    );
    assert!(!app.locked(app.idx));
    text(&mut app);
    app.quit();
    assert!(done.is_subset(&app.progress.done), "nothing is forgotten");
    let solved = copy
        .root()
        .join(".rbe-saves/slot1/solved/exercises/00_hello/hello1.rs");
    assert_eq!(std::fs::read_to_string(solved).unwrap(), "// my answer\n");
}

#[test]
fn saves_by_keys() {
    let copy = Copy::new("slots");
    older_progress(&copy, "exercise:enums1");
    let hello = copy.root().join("exercises/00_hello/hello1.rs");
    let original = std::fs::read_to_string(&hello).unwrap();
    // The first look at a course outside git is taken as the original.
    reset::snapshot(&copy.root(), Path::new("exercises/00_hello/hello1.rs"));
    std::fs::write(&hello, "// mine\n").unwrap();

    let mut app = copy.open();
    choose(&mut app, Entry::Slot(2));
    assert_eq!(std::fs::read_to_string(&hello).unwrap(), original);
    assert!(app.progress.done.is_empty());
    assert_eq!(app.xp(), 0);

    key(&mut app, KeyCode::Char('m'));
    choose(&mut app, Entry::Slot(1));
    assert_eq!(std::fs::read_to_string(&hello).unwrap(), "// mine\n");
    assert!(app.is_done(step(&app, "exercise:structs1")));

    // One x asks, any other key cancels, two delete.
    key(&mut app, KeyCode::Char('m'));
    let mut entries = app.title_entries.iter();
    app.title_row = entries.position(|e| *e == Entry::Slot(1)).unwrap();
    key(&mut app, KeyCode::Char('x'));
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::Char('x'));
    assert_eq!(std::fs::read_to_string(&hello).unwrap(), "// mine\n");
    key(&mut app, KeyCode::Char('x'));
    assert_eq!(std::fs::read_to_string(&hello).unwrap(), original);
    assert!(app.progress.done.is_empty());
}

#[test]
fn practice_offers_what_was_hard() {
    let copy = Copy::new("practice");
    older_progress(&copy, "exercise:enums1");
    let mut app = copy.open();
    let today = stats::today();
    app.stats.begin("exercise:structs1");
    app.stats.attempt_mut("exercise:structs1").unwrap().fails = 6;
    app.stats.clear("exercise:structs1", today - 4, false);
    app.show_title();
    let i = step(&app, "exercise:structs1");
    assert!(text(&mut app).contains("Practise again"));
    choose(&mut app, Entry::Practise(i));
    assert_eq!(app.idx, i);
    assert!(app.is_done(i), "it stays solved meanwhile");
    assert!(!app.settled());
    result(&mut app, true);
    assert!(app.results.as_ref().unwrap().cleared.is_best);
}

#[test]
fn breaks_do_not_count() {
    let copy = Copy::new("clock");
    older_progress(&copy, "exercise:hello1");
    let mut app = copy.open();
    choose(&mut app, Entry::Continue);
    let ago = |s| Instant::now() - Duration::from_secs(s);
    app.last_tick = ago(30);
    app.run_clock();
    let seconds = |app: &mut App| app.attempt_mut().unwrap().seconds;
    assert_eq!(seconds(&mut app), 30);
    // Away for ten minutes: neither the wait nor the key that ends it adds the time.
    (app.last_tick, app.last_activity) = (ago(20), ago(600));
    key(&mut app, KeyCode::Char('j'));
    assert_eq!(seconds(&mut app), 30);
    // Nor does time in the menu.
    key(&mut app, KeyCode::Char('m'));
    app.last_tick = ago(100);
    key(&mut app, KeyCode::Down);
    assert_eq!(seconds(&mut app), 30);
}

#[test]
fn every_screen_fits_any_size() {
    let copy = Copy::new("sizes");
    older_progress(&copy, "exercise:enums1");
    let mut app = copy.open();
    for (w, h) in [
        (1, 1),
        (12, 4),
        (30, 8),
        (50, 15),
        (80, 24),
        (110, 36),
        (220, 70),
    ] {
        app.show_title();
        render(&mut app, w, h);
        app.screen = Screen::Stats;
        render(&mut app, w, h);
        app.screen = Screen::Step;
        app.enter(step(&app, "exercise:enums1"));
        app.progress.done.remove("exercise:enums1");
        app.stats.begin("exercise:enums1");
        result(&mut app, true);
        for ms in [0, 500, 1500, 3000, 9000] {
            app.results.as_mut().unwrap().since = Instant::now() - Duration::from_millis(ms);
            render(&mut app, w, h);
        }
        app.results = None;
        key(&mut app, KeyCode::Char('t'));
        render(&mut app, w, h);
    }
}

#[test]
fn leaving_asks_first() {
    let copy = Copy::new("leave");
    older_progress(&copy, "exercise:chapter1_mix");
    let mut app = copy.open();
    let press = |app: &mut App, code| app.on_key(KeyEvent::new(code, KeyModifiers::NONE));
    // From the menu and from a page; q asks, another key stays.
    for _ in 0..2 {
        assert!(matches!(press(&mut app, KeyCode::Char('q')), Action::None));
        let shown = text(&mut app);
        for part in [
            "So close!",
            "chapter 1 is closed",
            "a Loop Rider",
            "everything is saved",
        ] {
            assert!(shown.contains(part), "{part} missing in\n{shown}");
        }
        assert!(matches!(press(&mut app, KeyCode::Enter), Action::None));
        assert!(!text(&mut app).contains("chapter 1 is closed"));
        choose(&mut app, Entry::Continue);
    }
    press(&mut app, KeyCode::Char('q'));
    assert!(matches!(press(&mut app, KeyCode::Char('q')), Action::Quit));
    // Ctrl-C never asks.
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(matches!(app.on_key(ctrl_c), Action::Quit));

    // Any place in the course has goals, in order, and it fits everywhere.
    for i in 0..app.course.steps.len() {
        let goals = app.goals();
        assert!(goals.is_sorted_by_key(|g| g.minutes), "{goals:?}");
        assert!(goals.iter().all(|g| g.minutes > 0), "{goals:?}");
        assert_eq!(goals.is_empty(), app.gate().is_none());
        app.progress.done.insert(app.course.steps[i].key());
    }
    press(&mut app, KeyCode::Char('q'));
    for (w, h) in [(1, 1), (30, 8), (80, 24), (220, 70)] {
        render(&mut app, w, h);
    }
    assert!(text(&mut app).contains("whole course"));
}

/// Two computers that share a repository.
struct Two {
    here: Copy,
    there: Copy,
}

impl Two {
    fn new(name: &str) -> Two {
        let two = Two {
            here: Copy::new(&format!("{name}-here")),
            there: Copy::new(&format!("{name}-there")),
        };
        let init = std::process::Command::new("git")
            .args(["init", "--quiet", "--bare"])
            .arg(two.shared())
            .status();
        assert!(init.unwrap().success());
        for copy in [&two.here, &two.there] {
            let saves = copy.root().join(".rbe-saves");
            crate::sync::set_up(&saves, two.shared().to_str().unwrap()).unwrap();
        }
        two
    }
    fn shared(&self) -> PathBuf {
        self.here.0.join("shared.git")
    }
}

/// Runs the app until its menu row says this.
fn until(app: &mut App, what: &str) {
    let start = Instant::now();
    loop {
        app.tick();
        let line: String = app.sync_line().iter().map(|s| s.content.clone()).collect();
        if line.contains(what) {
            return;
        }
        let late = start.elapsed() > Duration::from_secs(30);
        assert!(!late, "{line:?} instead of {what:?}, {:?}", app.message);
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Solves an exercise with this text, as if in an editor.
fn solve(app: &mut App, name: &str, text: &str) {
    choose(app, Entry::Continue);
    app.enter(step(app, name));
    std::fs::write(app.exercise_file().unwrap(), text).unwrap();
    result(app, true);
}

fn source(copy: &Copy, app: &App, name: &str) -> String {
    let StepKind::Task(task) = &app.course.steps[step(app, name)].kind else {
        panic!("not an exercise");
    };
    std::fs::read_to_string(copy.root().join(&task.files[0])).unwrap()
}

const FIRST: &str = "exercise:first_line";
const SECOND: &str = "exercise:running_total";

#[test]
fn a_pass_on_one_computer_shows_up_on_another() {
    let two = Two::new("sync-pass");
    let mut app = two.here.open();
    until(&mut app, "up to date");
    solve(&mut app, FIRST, "// solved here\n");
    assert!(text(&mut app).contains("uploading…"));
    until(&mut app, "up to date, synced just now");
    assert!(text(&mut app).contains("uploaded ✓"));
    // Moved on before it was done: a word at the bottom.
    solve(&mut app, SECOND, "// solved, too\n");
    until(&mut app, "up to date");
    app.results = None;
    app.message = None;
    app.syncing.upload = Upload::Sending; // the real one may be done already
    app.uploaded(true);
    assert!(text(&mut app).contains("Save uploaded."));

    let mut other = two.there.open();
    assert!(!other.is_done(step(&other, FIRST)), "the menu doesn't wait");
    until(&mut other, "up to date");
    assert!(other.is_done(step(&other, FIRST)));
    assert_eq!(source(&two.there, &other, FIRST), "// solved here\n");
    assert!(text(&mut other).contains("got newer work"));
}

#[test]
fn newer_work_waits_while_someone_is_working() {
    let two = Two::new("sync-waits");
    // One after the other: opened together, both would send their first save.
    let mut app = two.here.open();
    until(&mut app, "up to date");
    let mut other = two.there.open();
    until(&mut other, "up to date");
    solve(&mut app, FIRST, "// solved here\n");
    until(&mut app, "up to date");

    // The other computer doesn't know yet: its push is refused.
    let before = source(&two.there, &other, FIRST);
    solve(&mut other, SECOND, "// solved there\n");
    until(&mut other, "newer work from");
    assert_eq!(
        source(&two.there, &other, FIRST),
        before,
        "files stay as they are"
    );
    assert!(other.message.as_ref().unwrap().0.contains("Newer work"));

    other.show_title();
    assert!(text(&mut other).contains("press enter to get it"));
    other.tick();
    assert_eq!(
        source(&two.there, &other, FIRST),
        before,
        "not without asking"
    );
    choose(&mut other, Entry::Sync);
    until(&mut other, "up to date");
    assert_eq!(source(&two.there, &other, FIRST), "// solved here\n");
    assert_eq!(source(&two.there, &other, SECOND), "// solved there\n");
    assert!(other.is_done(step(&other, FIRST)) && other.is_done(step(&other, SECOND)));

    app.show_title();
    choose(&mut app, Entry::Sync);
    until(&mut app, "up to date");
    assert!(app.is_done(step(&app, SECOND)));
}

#[test]
fn work_that_could_not_be_sent_is_mentioned() {
    let two = Two::new("sync-offline");
    let mut app = two.here.open();
    until(&mut app, "up to date");
    key(&mut app, KeyCode::Char('q'));
    assert!(text(&mut app).contains("everything is saved"));
    key(&mut app, KeyCode::Char('x'));

    let unplugged = two.here.0.join("unplugged");
    std::fs::rename(two.shared(), &unplugged).unwrap();
    solve(&mut app, FIRST, "// solved here\n");
    until(
        &mut app,
        "not uploaded yet: 1 finished step, 1 changed file · couldn't sync",
    );
    assert!(text(&mut app).contains("not uploaded, will try again"));
    app.results = None;
    app.show_title();
    key(&mut app, KeyCode::Char('q'));
    let screen = text(&mut app);
    assert!(
        screen.contains("Not uploaded yet: 1 finished step"),
        "{screen}"
    );
    assert!(screen.contains("saved on this computer"), "{screen}");
    key(&mut app, KeyCode::Char('x'));

    std::fs::rename(&unplugged, two.shared()).unwrap();
    choose(&mut app, Entry::Sync);
    until(&mut app, "up to date");
    assert!(text(&mut app).contains("Synced."));
}

#[test]
fn without_a_repository_the_menu_shows_how() {
    let copy = Copy::new("sync-none");
    let mut app = copy.open();
    assert!(text(&mut app).contains("not connected"));
    choose(&mut app, Entry::Sync);
    assert!(text(&mut app).contains("rbe sync setup"));
}
