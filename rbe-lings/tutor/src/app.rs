//! The tutor's state machine: read a page → try the exercise → submit → next.

mod leave;
mod profile;
mod results;
#[cfg(test)]
pub(crate) mod save_tests;
mod title;
mod widgets;

use self::leave::Leaving;
use self::results::Results;
use self::title::Entry;
use self::widgets::{bar, stars};
use crate::check::{self, CheckResult};
use crate::course::{Course, Progress, StepKind, format_minutes, split_note};
use crate::markdown;
use crate::reset;
use crate::save::{self, Saves};
use crate::stats::{self, Stats};
use crate::sync::Sync;
use crate::theme;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, List, ListItem, ListState, Padding, Paragraph, Scrollbar,
    ScrollbarOrientation, ScrollbarState, Wrap,
};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant, SystemTime};

const READ_WIDTH: u16 = 100;
const SPINNER: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
/// Failed submits before the solution can be shown.
const SOLUTION_AFTER: u32 = 3;
/// The clock of an exercise stops after this long without a key or a change to the file...
const IDLE: Duration = Duration::from_secs(5 * 60);
/// ...or, while an editor has the terminal, this long without a change to the file.
pub const IDLE_IN_EDITOR: Duration = Duration::from_secs(15 * 60);
/// Saves happen at every step; this is how much time a crash could cost in between.
const AUTOSAVE: Duration = Duration::from_secs(60);

pub enum Action {
    None,
    Quit,
    Edit(PathBuf),
}

#[derive(Debug, PartialEq)]
enum Screen {
    Title,
    Step,
    Contents,
    Stats,
}

/// Scroll position of one pane; `max` and `page` are refreshed on every draw.
#[derive(Default, Clone, Copy)]
struct Scroll {
    pos: usize,
    max: usize,
    page: usize,
}

impl Scroll {
    fn by(&mut self, delta: isize) {
        self.pos = self.pos.saturating_add_signed(delta).min(self.max);
    }
    fn page_by(&mut self, pages: isize) {
        self.by(pages * self.page.saturating_sub(2).max(1) as isize);
    }
    fn at_end(&self) -> bool {
        self.pos >= self.max
    }
    /// Lay out `para` in `inner`, update the bounds and return the paragraph scrolled.
    fn apply<'a>(&mut self, para: Paragraph<'a>, inner: Rect) -> Paragraph<'a> {
        let total = para.line_count(inner.width);
        self.page = inner.height as usize;
        self.max = total.saturating_sub(self.page);
        self.pos = self.pos.min(self.max);
        para.scroll((self.pos as u16, 0))
    }
    fn scrollbar(&self, f: &mut Frame, area: Rect) {
        if self.max > 0 {
            let mut state = ScrollbarState::new(self.max).position(self.pos);
            f.render_stateful_widget(
                Scrollbar::new(ScrollbarOrientation::VerticalRight),
                area,
                &mut state,
            );
        }
    }
}

pub struct App {
    course: Course,
    progress: Progress,
    idx: usize,
    screen: Screen,
    message: Option<(String, Color)>,
    // reading
    page: Vec<Line<'static>>,
    page_scroll: Scroll,
    // exercise
    source: Vec<Line<'static>>,
    source_mtime: Option<SystemTime>,
    source_scroll: Scroll,
    output: Option<CheckResult>,
    output_lines: Vec<Line<'static>>,
    output_scroll: Scroll,
    focus_output: bool,
    show_hint: bool,
    show_solution: bool,
    checking: Option<Receiver<CheckResult>>,
    /// `r` was pressed once; a second `r` resets the exercise.
    confirm_reset: bool,
    /// Which of the task's files is shown (milestones can have several).
    file_idx: usize,
    tick: usize,
    // contents
    contents: ListState,
    contents_items: Vec<Row>,
    /// Chapters whose steps are listed in the contents; the others show only their heading.
    expanded: BTreeSet<usize>,
    appendix_open: bool,
    /// Asking whether to leave.
    leaving: Option<Leaving>,
    // saves and stats
    /// `None` in tests, or if the save folder can't be used: then only progress is kept.
    saves: Option<Saves>,
    /// `None` unless the learner connected a repository with `rbe sync`.
    sync: Option<Sync>,
    stats: Stats,
    /// Shown over the exercise that just passed.
    results: Option<Results>,
    stats_scroll: Scroll,
    title_entries: Vec<Entry>,
    title_row: usize,
    /// `x` was pressed once on this slot; a second `x` deletes it.
    confirm_delete: Option<usize>,
    // time
    born: Instant,
    last_tick: Instant,
    last_activity: Instant,
    last_save: Instant,
    /// Time on the current exercise that isn't in its attempt yet (that counts whole seconds).
    clock: Duration,
}

/// A row of the contents: a chapter heading or one of its steps.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Row {
    /// The one line that holds all topics of the appendix.
    Appendix,
    Chapter(usize),
    Step(usize),
}

impl App {
    pub fn new(course: Course) -> App {
        let progress = Progress::load(&course.progress_file);
        let mut app = App {
            course,
            progress,
            idx: 0,
            screen: Screen::Step,
            message: None,
            page: Vec::new(),
            page_scroll: Scroll::default(),
            source: Vec::new(),
            source_mtime: None,
            source_scroll: Scroll::default(),
            output: None,
            output_lines: Vec::new(),
            output_scroll: Scroll::default(),
            focus_output: false,
            show_hint: false,
            show_solution: false,
            checking: None,
            confirm_reset: false,
            file_idx: 0,
            tick: 0,
            contents: ListState::default(),
            contents_items: Vec::new(),
            expanded: BTreeSet::new(),
            appendix_open: false,
            leaving: None,
            saves: None,
            sync: None,
            stats: Stats::default(),
            results: None,
            stats_scroll: Scroll::default(),
            title_entries: vec![Entry::Continue],
            title_row: 0,
            confirm_delete: None,
            born: Instant::now(),
            last_tick: Instant::now(),
            last_activity: Instant::now(),
            last_save: Instant::now(),
            clock: Duration::ZERO,
        };
        app.enter(app.resume_at());
        app
    }

    /// Opens the save slots, and finds pages that changed since they were read. Not part of `new`,
    /// so tests never touch the learner's files.
    pub fn open_saves(&mut self) {
        let files: BTreeSet<PathBuf> = self
            .course
            .steps
            .iter()
            .filter_map(|s| match &s.kind {
                StepKind::Task(t) => Some(t.files.clone()),
                StepKind::Read { .. } => None,
            })
            .flatten()
            .collect();
        let files = files.into_iter().collect();
        match Saves::open(&self.course.root, &self.course.progress_file, files) {
            Ok(saves) => {
                self.saves = Some(saves);
                self.reload();
                match Sync::open(&self.course.root.join(save::DIR)) {
                    Ok(sync) => self.sync = sync,
                    Err(e) => self.message = Some((format!("Not synced: {e:#}."), theme::gold())),
                }
                self.sync_now();
            }
            Err(e) => {
                self.message = Some((
                    format!("Save slots are off, only progress is kept: {e:#}"),
                    theme::bad(),
                ));
            }
        }
    }

    /// The menu, with what opening the saves had to say.
    pub fn start(&mut self) {
        let message = self.message.take();
        self.show_title();
        self.message = message;
    }

    pub fn syncs(&self) -> bool {
        self.sync.is_some()
    }

    /// The last thing the learner was told.
    pub fn last_message(&self) -> Option<&str> {
        self.message.as_ref().map(|(text, _)| text.as_str())
    }

    /// Exchanges the saves with the other computers. Only at the start and on leaving: it can
    /// change the exercise files. Returns whether it worked.
    pub fn sync_now(&mut self) -> bool {
        if self.sync.is_none() || self.saves.is_none() {
            return false;
        }
        self.message = None;
        self.save();
        if self.message.is_some() {
            return false; // not even saved here: that message matters more
        }
        let (Some(sync), Some(saves)) = (&mut self.sync, &mut self.saves) else {
            return false;
        };
        let result = sync.run(|| saves.reopen());
        let worked = result.is_ok();
        let (message, colour) = match result {
            Ok(report) => {
                if report.received {
                    self.reload();
                }
                match report.conflicts.len() {
                    0 if report.received => (
                        "Synced: got newer work from another computer.".into(),
                        theme::good(),
                    ),
                    0 => ("Synced.".into(), theme::good()),
                    n => (
                        format!(
                            "Synced. {n} file(s) had changed on both computers: the other version is in .rbe-saves/{}.",
                            report.conflicts[0]
                        ),
                        theme::gold(),
                    ),
                }
            }
            Err(e) => (
                format!("Saved on this computer, but not synced: {e:#}."),
                theme::gold(),
            ),
        };
        self.message = Some((message, colour));
        worked
    }

    /// Takes over the progress and stats of the slot that was just opened.
    fn reload(&mut self) {
        self.progress = Progress::load(&self.course.progress_file);
        self.stats = Stats::default();
        if let Some(saves) = &self.saves {
            match saves.stats(saves.active) {
                Ok(stats) => self.stats = stats,
                Err(e) => {
                    // Without the slots, the damaged file isn't overwritten.
                    self.message = Some((format!("Save slots are off: {e:#}"), theme::bad()));
                    self.saves = None;
                }
            }
        }
        self.find_changed_pages();
        self.enter(self.resume_at());
    }

    /// Pages that were read and have changed since become unread again.
    fn find_changed_pages(&mut self) {
        for step in &self.course.steps {
            let StepKind::Read { note, .. } = &step.kind else {
                continue;
            };
            let key = step.key();
            if !self.progress.done.contains(&key) {
                continue;
            }
            let now = page_version(&step.kind);
            let changed = match self.stats.pages.get(&key) {
                Some(read) => *read != now,
                // Read before versions were kept, which is also before there were notes.
                None => note.is_some(),
            };
            if changed {
                self.progress.done.remove(&key);
                self.stats.updated.insert(key);
            } else {
                self.stats.pages.insert(key, now);
            }
        }
    }

    /// The step the learner was on, or else the first one still to do.
    fn resume_at(&self) -> usize {
        let app = self;
        app.progress
            .at
            .as_ref()
            .and_then(|key| app.course.steps.iter().position(|s| &s.key() == key))
            .filter(|&i| !app.locked(i))
            .or_else(|| (0..app.course.steps.len()).find(|&i| !app.is_done(i) && !app.locked(i)))
            .unwrap_or(app.course.steps.len() - 1)
    }

    // ───────────────────────── navigation ─────────────────────────

    fn is_done(&self, i: usize) -> bool {
        self.progress.done.contains(&self.course.steps[i].key())
    }

    /// The first exercise or milestone, outside optional chapters, that hasn't passed yet. Tasks
    /// after it are locked; reading pages and lessons never are.
    fn gate(&self) -> Option<usize> {
        (0..self.course.steps.len()).find(|&i| {
            let step = &self.course.steps[i];
            matches!(step.kind, StepKind::Task(_)) && !step.optional && !self.is_done(i)
        })
    }

    fn locked(&self, i: usize) -> bool {
        self.locked_by(self.gate(), i)
    }

    /// `locked`, with the gate already computed (the contents view checks every step).
    fn locked_by(&self, gate: Option<usize>, i: usize) -> bool {
        let step = &self.course.steps[i];
        match &step.kind {
            StepKind::Read { .. } => false,
            // The pages to look things up have exercises too, for whoever likes.
            StepKind::Task(t) if step.optional && !t.is_milestone() => false,
            StepKind::Task(_) => gate.is_some_and(|g| i > g),
        }
    }

    /// "finish `name` first", naming the task that gates the rest.
    fn gate_message(&self, what: &str) -> String {
        match self.gate().map(|g| &self.course.steps[g].kind) {
            Some(StepKind::Task(t)) => format!("{what}: pass `{}` first.", t.name),
            _ => format!("{what}."),
        }
    }

    fn save(&mut self) {
        self.last_save = Instant::now();
        // The slot first: it notices when another window has switched to a different save.
        if let Some(saves) = &self.saves
            && let Err(e) = saves.sync(&self.progress, &self.stats)
        {
            self.message = Some((format!("Not saved: {e:#}."), theme::bad()));
            return;
        }
        if let Err(e) = self.progress.save(&self.course.progress_file) {
            self.message = Some((format!("Couldn't save progress: {e}"), theme::bad()));
        }
    }

    /// Saves everything, before leaving.
    pub fn quit(&mut self) {
        self.run_clock();
        self.save();
    }

    // ───────────────────────── time ─────────────────────────

    /// The learner did something: the clock runs on.
    fn touch(&mut self) {
        self.last_activity = Instant::now();
    }

    /// Adds the time since the last call to the current attempt, if somebody is working on it.
    fn run_clock(&mut self) {
        let passed = self.last_tick.elapsed();
        self.last_tick = Instant::now();
        let working = self.screen == Screen::Step
            && self.leaving.is_none()
            && self.checking.is_none()
            && self.last_activity.elapsed() < IDLE;
        if working {
            self.count(passed);
        }
    }

    fn count(&mut self, time: Duration) {
        let key = self.course.steps[self.idx].key();
        if let Some(attempt) = self.stats.attempt_mut(&key) {
            self.clock += time;
            attempt.seconds += self.clock.as_secs() as u32;
            self.clock = Duration::from_nanos(self.clock.subsec_nanos() as u64);
        }
    }

    fn attempt_mut(&mut self) -> Option<&mut stats::Attempt> {
        let key = self.course.steps[self.idx].key();
        self.stats.attempt_mut(&key)
    }

    /// Failed submits in the current attempt.
    fn fails(&self) -> u32 {
        let key = self.course.steps[self.idx].key();
        let task = self.stats.task(&key);
        task.and_then(|t| t.attempt.as_ref()).map_or(0, |a| a.fails)
    }

    /// Whether the exercise was solved and isn't being done again.
    fn settled(&self) -> bool {
        let key = self.course.steps[self.idx].key();
        self.is_done(self.idx) && self.stats.task(&key).is_none_or(|t| t.attempt.is_none())
    }

    /// How long the main loop may wait before drawing again.
    pub fn frame(&self) -> Duration {
        let moving = self.results.as_ref().is_some_and(Results::animating);
        Duration::from_millis(match self.screen {
            _ if theme::plain() => 100,
            _ if moving => 33,
            _ if self.leaving.is_some() => 66,
            Screen::Title => 66,
            _ => 100,
        })
    }

    fn enter(&mut self, idx: usize) {
        self.run_clock();
        self.clock = Duration::ZERO;
        self.results = None;
        self.idx = idx;
        let key = self.course.steps[idx].key();
        if matches!(self.course.steps[idx].kind, StepKind::Task(_)) && !self.is_done(idx) {
            self.stats.begin(&key);
        }
        self.progress.at = Some(key);
        self.touch();
        self.save();
        self.page_scroll = Scroll::default();
        self.source_scroll = Scroll::default();
        self.output = None;
        self.output_lines.clear();
        self.output_scroll = Scroll::default();
        self.focus_output = false;
        self.show_hint = false;
        self.show_solution = false;
        self.checking = None;
        self.confirm_reset = false;
        self.file_idx = 0;
        match &self.course.steps[idx].kind {
            StepKind::Read { file, note, .. } => {
                self.page = match std::fs::read_to_string(file) {
                    Ok(md) => {
                        let note = note
                            .as_ref()
                            .and_then(|n| std::fs::read_to_string(n).ok())
                            .unwrap_or_default();
                        match split_note(&note) {
                            Some((before, after)) => markdown::render_with_note(&md, before, after),
                            None => markdown::render(&md),
                        }
                    }
                    Err(e) => vec![Line::from(format!(
                        "⚠ rbe couldn't read {}: {e}",
                        file.display()
                    ))],
                };
            }
            StepKind::Task(_) => self.load_source(),
        }
    }

    fn exercise_file(&self) -> Option<PathBuf> {
        match &self.course.steps[self.idx].kind {
            StepKind::Task(t) => {
                let rel = if self.show_solution {
                    &t.solutions[self.file_idx]
                } else {
                    &t.files[self.file_idx]
                };
                Some(self.course.root.join(rel))
            }
            StepKind::Read { .. } => None,
        }
    }

    fn load_source(&mut self) {
        let Some(file) = self.exercise_file() else {
            return;
        };
        if let StepKind::Task(t) = &self.course.steps[self.idx].kind {
            reset::snapshot(&self.course.root, &t.files[self.file_idx]);
        }
        self.source_mtime = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        self.source = match std::fs::read_to_string(&file) {
            Ok(code) => markdown::source(&code),
            Err(e) => vec![Line::from(format!(
                "⚠ rbe couldn't read {}: {e}",
                file.display()
            ))],
        };
    }

    fn next(&mut self) {
        let last = self.idx + 1 >= self.course.steps.len();
        match &self.course.steps[self.idx].kind {
            StepKind::Read { .. } => {
                if !self.page_scroll.at_end() && !self.is_done(self.idx) {
                    self.message = Some((
                        "Read to the end of the page first (space pages down, G jumps to the end)."
                            .into(),
                        theme::gold(),
                    ));
                    return;
                }
                let step = &self.course.steps[self.idx];
                let key = step.key();
                self.stats
                    .pages
                    .insert(key.clone(), page_version(&step.kind));
                self.stats.updated.remove(&key);
                self.progress.done.insert(key);
            }
            StepKind::Task(_) => {
                if !self.is_done(self.idx) {
                    self.message = Some((
                        "Submit a passing solution first: press s to check your work.".into(),
                        theme::gold(),
                    ));
                    return;
                }
            }
        }
        if last {
            self.save();
            self.message = Some((
                "🎉 You reached the end of the course!".into(),
                theme::good(),
            ));
            return;
        }
        // Reading ahead is allowed, but exercises ahead of your progress are skipped over.
        let target = (self.idx + 1..self.course.steps.len()).find(|&i| !self.locked(i));
        let skipped = target.unwrap_or(self.course.steps.len()) - (self.idx + 1);
        match target {
            Some(i) => {
                self.enter(i);
                if skipped > 0 {
                    let what = if skipped == 1 {
                        "Skipped a locked exercise".to_string()
                    } else {
                        format!("Skipped {skipped} locked exercises")
                    };
                    self.message = Some((self.gate_message(&what), theme::gold()));
                }
            }
            None => {
                self.save();
                self.message = Some((
                    self.gate_message("The rest of the course is locked"),
                    theme::gold(),
                ));
            }
        }
    }

    // ───────────────────────── exercises ─────────────────────────

    fn submit(&mut self) {
        if self.checking.is_some() {
            return;
        }
        let StepKind::Task(task) = &self.course.steps[self.idx].kind else {
            return;
        };
        let (tx, rx) = mpsc::channel();
        let (root, ex) = (self.course.root.clone(), task.clone());
        std::thread::spawn(move || {
            let _ = tx.send(check::check(&root, &ex));
        });
        self.run_clock();
        self.results = None;
        self.checking = Some(rx);
        self.show_solution = false;
        self.load_source();
        self.message = None;
    }

    /// Called every loop iteration: collect a finished check, notice edits made in another window.
    pub fn tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        self.run_clock();
        if self.saves.is_some() && self.last_save.elapsed() > AUTOSAVE && self.checking.is_none() {
            self.save();
        }
        if let Some(Err(e)) = self.sync.as_mut().and_then(Sync::poll) {
            self.message = Some((
                format!("Saved on this computer. It syncs when you quit ({e:#})."),
                theme::gold(),
            ));
        }
        if let Some(rx) = &self.checking
            && let Ok(result) = rx.try_recv()
        {
            self.checking = None;
            self.touch();
            let passed = result.ok;
            if passed {
                self.passed(result.clippy_clean);
            } else {
                if let Some(attempt) = self.attempt_mut() {
                    attempt.fails += 1;
                }
                let start = match first_problem(&result.output) {
                    Some(p) => format!("Start here: {p}"),
                    None => "See the output below.".to_string(),
                };
                let extra = if self.fails() == SOLUTION_AFTER {
                    " (Stuck? The solution is available with v.)"
                } else {
                    ""
                };
                self.message = Some((format!("✗ Not yet. {start}{extra}"), theme::bad()));
            }
            self.save();
            if passed {
                self.push_soon();
            }
            self.output_lines = colour_output(&result.output);
            self.output = Some(result);
            self.output_scroll = Scroll::default();
            self.focus_output = true;
        }
        if self.tick.is_multiple_of(10)
            && !self.show_solution
            && self.screen == Screen::Step
            && let Some(file) = self.exercise_file()
        {
            let mtime = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
            if mtime != self.source_mtime {
                self.touch();
                self.load_source();
                self.message = Some(("File changed. Press s to submit it.".into(), theme::info()));
            }
        }
    }

    /// Sends the exercise that just passed to the repository, without waiting for it.
    fn push_soon(&mut self) {
        let what = format!("passed {}", self.course.steps[self.idx].key());
        if let Some(sync) = &mut self.sync
            && let Err(e) = sync.push_soon(&what)
        {
            self.message = Some((format!("Not synced: {e:#}."), theme::bad()));
        }
    }

    /// When the file being edited last changed.
    pub fn edited_at(&self) -> Option<SystemTime> {
        let file = self.exercise_file()?;
        std::fs::metadata(file).and_then(|m| m.modified()).ok()
    }

    /// The editor closed. `worked` is how long it was in use.
    pub fn after_edit(&mut self, worked: Duration) {
        self.count(worked);
        self.last_tick = Instant::now();
        self.touch();
        self.load_source();
        self.message = Some((
            "Back from the editor. Press s to submit.".into(),
            theme::info(),
        ));
    }

    // ───────────────────────── keys ─────────────────────────

    pub fn on_key(&mut self, key: KeyEvent) -> Action {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Action::Quit;
        }
        // Before `touch`, so a break doesn't count after all once a key ends it.
        self.run_clock();
        self.touch();
        if self.leaving.take().is_some() {
            return match key.code {
                KeyCode::Char('q') => Action::Quit,
                _ => Action::None,
            };
        }
        match self.key(key) {
            Action::Quit => {
                self.leaving = Some(Leaving::new());
                Action::None
            }
            action => action,
        }
    }

    /// A key on the current screen. `Quit` asks first.
    fn key(&mut self, key: KeyEvent) -> Action {
        match self.screen {
            Screen::Title => return self.title_key(key),
            Screen::Contents => return self.contents_key(key),
            Screen::Stats => {
                match key.code {
                    KeyCode::Char('q') => return Action::Quit,
                    KeyCode::Down | KeyCode::Char('j') => self.stats_scroll.by(1),
                    KeyCode::Up | KeyCode::Char('k') => self.stats_scroll.by(-1),
                    _ => self.show_title(),
                }
                return Action::None;
            }
            Screen::Step => {}
        }
        if let Some(results) = &self.results {
            match key.code {
                KeyCode::Char('q') => return Action::Quit,
                KeyCode::Char('n') | KeyCode::Right => {}
                // Enter also submits: don't let a second press skip the results.
                KeyCode::Enter if results.since.elapsed() < Duration::from_millis(800) => {
                    return Action::None;
                }
                KeyCode::Enter => {
                    self.next();
                    return Action::None;
                }
                _ => {
                    self.results = None;
                    return Action::None;
                }
            }
        }
        let is_exercise = matches!(self.course.steps[self.idx].kind, StepKind::Task(_));
        if !matches!(key.code, KeyCode::Char('n') | KeyCode::Right) {
            self.message = None;
        }
        let confirming = std::mem::take(&mut self.confirm_reset);
        let pane = if !is_exercise {
            &mut self.page_scroll
        } else if self.focus_output && self.output.is_some() {
            &mut self.output_scroll
        } else {
            &mut self.source_scroll
        };
        match key.code {
            KeyCode::Char('q') => return Action::Quit,
            KeyCode::Char('m') | KeyCode::Esc => {
                self.show_title();
                return Action::None;
            }
            KeyCode::Down | KeyCode::Char('j') => pane.by(1),
            KeyCode::Up | KeyCode::Char('k') => pane.by(-1),
            KeyCode::PageDown | KeyCode::Char(' ') | KeyCode::Char('f') => pane.page_by(1),
            KeyCode::PageUp | KeyCode::Char('b') => pane.page_by(-1),
            KeyCode::Home | KeyCode::Char('g') => pane.pos = 0,
            KeyCode::End | KeyCode::Char('G') => pane.pos = pane.max,
            KeyCode::Char('n') | KeyCode::Right => self.next(),
            KeyCode::Char('p') | KeyCode::Left => {
                if let Some(i) = (0..self.idx).rev().find(|&i| !self.locked(i)) {
                    self.enter(i);
                }
            }
            KeyCode::Char('t') | KeyCode::Char('c') => self.open_contents(),
            _ if !is_exercise => {}
            KeyCode::Char('e') => {
                self.show_solution = false;
                return self.exercise_file().map_or(Action::None, Action::Edit);
            }
            KeyCode::Char('s') | KeyCode::Enter => self.submit(),
            KeyCode::Char('h') => {
                self.show_hint = !self.show_hint;
                if let Some(attempt) = self.attempt_mut() {
                    attempt.hint = true;
                }
            }
            KeyCode::Tab => {
                if self.output.is_some() {
                    self.focus_output = !self.focus_output;
                }
            }
            KeyCode::Char('r') => self.reset_key(confirming),
            KeyCode::Char('o') => self.next_file(),
            KeyCode::Char('v') => {
                if self.settled() || self.fails() >= SOLUTION_AFTER || self.show_solution {
                    self.show_solution = !self.show_solution;
                    if let Some(attempt) = self.attempt_mut() {
                        attempt.peeked = true;
                    }
                    self.source_scroll = Scroll::default();
                    self.focus_output = false;
                    self.load_source();
                } else {
                    self.message = Some((
                        format!(
                            "The solution unlocks after {SOLUTION_AFTER} failed submits ({} so far). Try the hint (h) first.",
                            self.fails()
                        ),
                        theme::gold(),
                    ));
                }
            }
            _ => {}
        }
        Action::None
    }

    fn next_file(&mut self) {
        let StepKind::Task(t) = &self.course.steps[self.idx].kind else {
            return;
        };
        if t.files.len() < 2 {
            return;
        }
        self.file_idx = (self.file_idx + 1) % t.files.len();
        self.source_scroll = Scroll::default();
        self.focus_output = false;
        self.load_source();
    }

    fn reset_key(&mut self, confirming: bool) {
        let StepKind::Task(t) = &self.course.steps[self.idx].kind else {
            return;
        };
        let rel = t.files[self.file_idx].clone();
        if self.checking.is_some() {
            return;
        }
        if !confirming {
            self.confirm_reset = true;
            self.message = Some((
                format!(
                    "Press r again to reset {} to its original (your version gets backed up).",
                    rel.display()
                ),
                theme::gold(),
            ));
            return;
        }
        self.reset_file();
    }

    /// Puts the file on screen back to its original. For a solved exercise that starts a new
    /// attempt.
    fn reset_file(&mut self) {
        let StepKind::Task(t) = &self.course.steps[self.idx].kind else {
            return;
        };
        let rel = t.files[self.file_idx].clone();
        let backups = self.saves.as_ref().map(Saves::backup_dir);
        match reset::reset(&self.course.root, &rel, backups.as_deref()) {
            Ok(backup) => {
                self.show_solution = false;
                self.output = None;
                self.output_lines.clear();
                self.focus_output = false;
                self.source_scroll = Scroll::default();
                self.results = None;
                self.load_source();
                let key = self.course.steps[self.idx].key();
                self.stats.begin(&key);
                self.message = Some(match backup {
                    Some(b) => (
                        format!("Reset. Your previous version is in {}.", b.display()),
                        theme::info(),
                    ),
                    None => (
                        "Already the original: nothing to reset.".into(),
                        theme::info(),
                    ),
                });
            }
            Err(e) => self.message = Some((format!("Couldn't reset: {e}"), theme::bad())),
        }
    }

    /// Opens the contents with only the current chapter expanded, the current step selected.
    fn open_contents(&mut self) {
        let chapter = self.course.steps[self.idx].chapter;
        self.expanded = BTreeSet::from([chapter]);
        self.appendix_open = self.topic(chapter).is_some();
        self.rebuild_contents(Row::Step(self.idx));
        self.screen = Screen::Contents;
    }

    /// Lists every chapter heading, and the steps of the expanded chapters; selects `select`
    /// (or its chapter's heading, if it's a step of a collapsed chapter).
    fn rebuild_contents(&mut self, select: Row) {
        self.contents_items.clear();
        let mut chapter = usize::MAX;
        for (i, step) in self.course.steps.iter().enumerate() {
            if step.chapter != chapter {
                chapter = step.chapter;
                if self.topic(chapter).is_some() {
                    if !self.contents_items.contains(&Row::Appendix) {
                        self.contents_items.push(Row::Appendix);
                    }
                    if !self.appendix_open {
                        break;
                    }
                }
                self.contents_items.push(Row::Chapter(chapter));
            }
            if self.expanded.contains(&chapter) {
                self.contents_items.push(Row::Step(i));
            }
        }
        let fallback = match select {
            Row::Step(i) => Row::Chapter(self.course.steps[i].chapter),
            row => row,
        };
        let row = self
            .contents_items
            .iter()
            .position(|r| *r == select)
            .or_else(|| self.contents_items.iter().position(|r| *r == fallback))
            .unwrap_or(0);
        self.contents.select(Some(row));
    }

    fn selected_row(&self) -> Row {
        let sel = self.contents.selected().unwrap_or(0);
        self.contents_items
            .get(sel)
            .copied()
            .unwrap_or(Row::Chapter(0))
    }

    /// The topic, if this chapter is part of the appendix.
    fn topic(&self, chapter: usize) -> Option<&str> {
        self.course.chapters[chapter].strip_prefix("Appendix · ")
    }

    fn open_appendix(&mut self, open: bool) {
        self.appendix_open = open;
        self.rebuild_contents(Row::Appendix);
    }

    fn set_expanded(&mut self, chapter: usize, open: bool) {
        if open {
            self.expanded.insert(chapter);
        } else {
            self.expanded.remove(&chapter);
        }
        self.rebuild_contents(Row::Chapter(chapter));
    }

    fn contents_key(&mut self, key: KeyEvent) -> Action {
        let last = self.contents_items.len().saturating_sub(1);
        let sel = self.contents.selected().unwrap_or(0);
        let mut select = |row: usize| self.contents.select(Some(row.min(last)));
        match key.code {
            KeyCode::Char('q') => return Action::Quit,
            KeyCode::Esc | KeyCode::Char('t') | KeyCode::Char('c') => self.screen = Screen::Step,
            KeyCode::Down | KeyCode::Char('j') => select(sel + 1),
            KeyCode::Up | KeyCode::Char('k') => select(sel.saturating_sub(1)),
            KeyCode::PageDown | KeyCode::Char(' ') => select(sel + 20),
            KeyCode::PageUp | KeyCode::Char('b') => select(sel.saturating_sub(20)),
            KeyCode::Home | KeyCode::Char('g') => select(0),
            KeyCode::End | KeyCode::Char('G') => select(last),
            // Expand / collapse.
            KeyCode::Right | KeyCode::Char('l') => match self.selected_row() {
                Row::Appendix => self.open_appendix(true),
                Row::Chapter(c) => self.set_expanded(c, true),
                Row::Step(_) => {}
            },
            KeyCode::Left | KeyCode::Char('h') => {
                match self.selected_row() {
                    Row::Appendix => self.open_appendix(false),
                    // A closed topic: one level up.
                    Row::Chapter(c) if self.topic(c).is_some() && !self.expanded.contains(&c) => {
                        self.open_appendix(false);
                    }
                    Row::Chapter(c) => self.set_expanded(c, false),
                    Row::Step(i) => self.set_expanded(self.course.steps[i].chapter, false),
                }
            }
            KeyCode::Enter => match self.selected_row() {
                Row::Appendix => self.open_appendix(!self.appendix_open),
                Row::Chapter(c) => {
                    let open = !self.expanded.contains(&c);
                    self.set_expanded(c, open);
                }
                Row::Step(i) => {
                    if self.locked(i) {
                        self.message = Some((self.gate_message("Locked"), theme::gold()));
                    } else {
                        self.screen = Screen::Step;
                        self.enter(i);
                    }
                }
            },
            _ => {}
        }
        Action::None
    }

    /// Minutes still to go in `steps` (the ones not done yet).
    fn minutes_left(&self, steps: impl Iterator<Item = usize>) -> u32 {
        steps
            .filter(|&i| !self.is_done(i))
            .map(|i| self.course.steps[i].minutes)
            .sum()
    }

    fn chapter_steps(&self, chapter: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.course.steps.len()).filter(move |&i| self.course.steps[i].chapter == chapter)
    }

    // ───────────────────────── drawing ─────────────────────────

    pub fn draw(&mut self, f: &mut Frame) {
        self.draw_screen(f);
        self.draw_leaving(f, f.area());
    }

    fn draw_screen(&mut self, f: &mut Frame) {
        let [header, body, message, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(f.area());

        if matches!(self.screen, Screen::Title | Screen::Stats) {
            let full = Rect {
                height: header.height + body.height,
                ..header
            };
            match self.screen {
                Screen::Title => self.draw_title(f, full),
                _ => self.draw_stats(f, full),
            }
            self.draw_message(f, message);
            f.render_widget(self.keys_line(), footer);
            return;
        }

        // What's optional doesn't count.
        let counted = || (0..self.course.steps.len()).filter(|&i| !self.course.steps[i].optional);
        let total = counted().count();
        let done = counted().filter(|&i| self.is_done(i)).count();
        let chapter_idx = self.course.steps[self.idx].chapter;
        let chapter = &self.course.chapters[chapter_idx];
        let this_step = format_minutes(self.course.steps[self.idx].minutes);
        let chapter_left = match self.minutes_left(self.chapter_steps(chapter_idx)) {
            0 => "done".to_string(),
            m => format!("{} left", format_minutes(m)),
        };
        let course_left = format_minutes(self.minutes_left(counted()));
        let mut head = vec![
            Span::styled(
                " Rust by Example ",
                Style::new().fg(Color::Black).bg(theme::accent()).bold(),
            ),
            Span::styled(format!(" {chapter} "), Style::new().bold()),
        ];
        let used: usize = head.iter().map(Span::width).sum();
        let xp = format!("{} · {} XP", self.rank(), self.xp());
        // As much as fits next to the chapter title, longest first.
        let room = (header.width as usize).saturating_sub(used + 13);
        let percent = format!(" {}%", done * 100 / total);
        let status = [
            format!("{percent} · {xp} · step {this_step} · chapter {chapter_left} · all {course_left} left"),
            format!("{percent} · {xp} · chapter {chapter_left}"),
            format!("{percent} · {xp}"),
            percent.clone(),
        ]
        .into_iter()
        .find(|s| s.chars().count() <= room);
        if let Some(status) = status {
            head.push(Span::raw(" "));
            head.extend(bar(10, done, total, theme::good()));
            head.push(Span::styled(status, Style::new().fg(theme::dim())));
        }
        f.render_widget(Line::from(head), header);

        match self.screen {
            Screen::Contents => self.draw_contents(f, body),
            _ => match self.course.steps[self.idx].kind {
                StepKind::Read { .. } => self.draw_read(f, body),
                StepKind::Task(_) => self.draw_exercise(f, body),
            },
        }

        self.draw_message(f, message);
        f.render_widget(self.keys_line(), footer);
        self.draw_results(f, body);
    }

    fn draw_message(&self, f: &mut Frame, area: Rect) {
        if let Some((msg, color)) = &self.message {
            f.render_widget(
                Line::styled(format!(" {msg}"), Style::new().fg(*color).bold()),
                area,
            );
        }
    }

    fn keys_line(&self) -> Line<'static> {
        let key = |k: &str, what: &str, on: bool| {
            let (ks, ws) = if on {
                (
                    Style::new().fg(theme::info()).bold(),
                    Style::new().fg(Color::Gray),
                )
            } else {
                (Style::new().fg(theme::dim()), Style::new().fg(theme::dim()))
            };
            vec![
                Span::styled(format!(" {k}"), ks),
                Span::styled(format!(" {what} "), ws),
            ]
        };
        let mut spans = Vec::new();
        match (&self.screen, &self.course.steps[self.idx].kind) {
            (Screen::Title, _) => {
                spans.extend(key("↑↓/jk", "move", true));
                spans.extend(key("enter", "open", true));
                let on_slot =
                    matches!(self.title_entries.get(self.title_row), Some(Entry::Slot(_)));
                spans.extend(key("x", "delete save", on_slot));
                spans.extend(key("t", "contents", true));
            }
            (Screen::Stats, _) => {
                spans.extend(key("↑↓/jk", "scroll", true));
                spans.extend(key("esc", "back", true));
            }
            (Screen::Contents, _) => {
                spans.extend(key("↑↓/jk", "move", true));
                spans.extend(key("enter", "open / expand", true));
                spans.extend(key("←→/hl", "collapse / expand", true));
                spans.extend(key("g/G", "top / bottom", true));
                spans.extend(key("esc", "back", true));
            }
            (Screen::Step, StepKind::Read { .. }) => {
                spans.extend(key("↑↓/jk", "scroll", true));
                spans.extend(key("space/b", "page", true));
                spans.extend(key(
                    "n",
                    "next",
                    self.page_scroll.at_end() || self.is_done(self.idx),
                ));
                spans.extend(key("p", "prev", self.idx > 0));
                spans.extend(key("t", "contents", true));
                spans.extend(key("m", "menu", true));
            }
            (Screen::Step, StepKind::Task(t)) => {
                let solvable = self.settled() || self.fails() >= SOLUTION_AFTER;
                spans.extend(key("e", "edit", true));
                if t.files.len() > 1 {
                    spans.extend(key("o", "other file", true));
                }
                spans.extend(key("s", "submit", self.checking.is_none()));
                spans.extend(key("h", "hint", true));
                spans.extend(key("tab", "switch pane", self.output.is_some()));
                spans.extend(key("v", "solution", solvable));
                spans.extend(key("r", "reset", self.checking.is_none()));
                spans.extend(key("n", "next", self.is_done(self.idx)));
                spans.extend(key("p", "prev", self.idx > 0));
                spans.extend(key("t", "contents", true));
                spans.extend(key("m", "menu", true));
            }
        }
        spans.extend(key("q", "quit", true));
        Line::from(spans)
    }

    fn draw_read(&mut self, f: &mut Frame, area: Rect) {
        let width = area.width.min(READ_WIDTH);
        let area = Rect {
            x: area.x + (area.width - width) / 2,
            width,
            ..area
        };
        let title = self.course.steps[self.idx].title();
        let read = self.is_done(self.idx);
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(theme::dim()))
            .title(Line::from(vec![
                Span::styled(" ≡ ", Style::new().fg(theme::info())),
                Span::styled(format!("{title} "), Style::new().bold()),
                if read {
                    Span::styled("✓ read ", Style::new().fg(theme::good()))
                } else {
                    Span::raw("")
                },
            ]));
        let inner = block.inner(area);
        let inner = Rect {
            x: inner.x + 1,
            width: inner.width.saturating_sub(2),
            ..inner
        };
        let para = Paragraph::new(self.page.clone()).wrap(Wrap { trim: false });
        let para = self.page_scroll.apply(para, inner);
        let s = self.page_scroll;
        let (pct, hint) = if s.at_end() {
            (100, " end of page · n to continue ")
        } else if self.is_done(self.idx) {
            (s.pos * 100 / s.max.max(1), " read before · n to continue ")
        } else {
            (s.pos * 100 / s.max, " scroll to the end to continue ")
        };
        let block = block.title_bottom(Line::from(format!(" {pct}% ·{hint}")).right_aligned());
        f.render_widget(block, area);
        f.render_widget(para, inner);
        self.page_scroll.scrollbar(f, area);
    }

    fn draw_exercise(&mut self, f: &mut Frame, area: Rect) {
        let StepKind::Task(ex) = &self.course.steps[self.idx].kind else {
            return;
        };
        let hint_lines: Vec<Line> = ex.hint.lines().map(|l| Line::from(l.to_string())).collect();
        let hint_height = if self.show_hint {
            hint_lines.len() as u16 + 2
        } else {
            0
        };
        let has_output = self.output.is_some() || self.checking.is_some();
        let [source_area, output_area, hint_area] = Layout::vertical([
            Constraint::Min(5),
            Constraint::Percentage(if has_output { 45 } else { 0 }),
            Constraint::Length(hint_height),
        ])
        .areas(area);

        let status = if self.checking.is_some() {
            Span::styled(
                format!(
                    "{} checking… ",
                    SPINNER[self.born.elapsed().as_millis() as usize / 100 % SPINNER.len()]
                ),
                Style::new().fg(theme::gold()),
            )
        } else if self.settled() {
            let key = self.course.steps[self.idx].key();
            let stars = match self.stats.stars(&key) {
                Some(_) => stars(self.stats.stars(&key)).content.into_owned(),
                None => "before stats were kept".to_string(),
            };
            Span::styled(
                format!("✓ passed · {stars} "),
                Style::new().fg(theme::good()).bold(),
            )
        } else if self.output.is_some() {
            Span::styled("✗ not passing yet ", Style::new().fg(theme::bad()).bold())
        } else {
            Span::styled(
                match self.fails() {
                    0 => "not submitted ".to_string(),
                    1 => "1 try so far ".to_string(),
                    n => format!("{n} tries so far "),
                },
                Style::new().fg(theme::dim()),
            )
        };
        let focus = |on: bool| Style::new().fg(if on { theme::info() } else { theme::dim() });
        let kind = if ex.is_milestone() {
            "◆ Milestone"
        } else {
            "✎ Exercise"
        };
        let (label, path) = if self.show_solution {
            ("Solution".to_string(), &ex.solutions[self.file_idx])
        } else {
            (kind.to_string(), &ex.files[self.file_idx])
        };
        let which = if ex.files.len() > 1 {
            format!("[{}/{}] ", self.file_idx + 1, ex.files.len())
        } else {
            String::new()
        };
        let source_block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(focus(!self.focus_output || !has_output))
            .title(Line::from(vec![
                Span::styled(format!(" {label} {} ", ex.title), Style::new().bold()),
                Span::styled(
                    format!("{which}{} ", path.display()),
                    Style::new().fg(theme::dim()),
                ),
                status,
            ]));
        let inner = source_block.inner(source_area);
        let para = Paragraph::new(self.source.clone());
        let para = self.source_scroll.apply(para, inner);
        f.render_widget(source_block, source_area);
        f.render_widget(para, inner);
        self.source_scroll.scrollbar(f, source_area);

        if has_output {
            let ok = self.output.as_ref().is_some_and(|o| o.ok);
            let out_block = Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(focus(self.focus_output))
                .title(Span::styled(
                    if self.checking.is_some() {
                        " Checking… "
                    } else {
                        " Output "
                    },
                    Style::new()
                        .bold()
                        .fg(if ok { theme::good() } else { Color::Reset }),
                ));
            let inner = out_block.inner(output_area);
            let lines = if self.checking.is_some() {
                let track = inner.width.saturating_sub(4).clamp(1, 60) as usize;
                let ms = self.born.elapsed().as_millis() as usize;
                let x = match ms / 60 % (2 * track) {
                    _ if theme::plain() => 0,
                    x if x < track => x,
                    x => 2 * track - 1 - x,
                };
                vec![
                    Line::from("cargo build → test → clippy → run …"),
                    Line::default(),
                    Line::from(format!("{}🦀", " ".repeat(x))),
                    Line::styled("▔".repeat(track + 2), Style::new().fg(theme::dim())),
                ]
            } else {
                self.output_lines.clone()
            };
            let para = Paragraph::new(lines).wrap(Wrap { trim: false });
            let para = self.output_scroll.apply(para, inner);
            f.render_widget(out_block, output_area);
            f.render_widget(para, inner);
            self.output_scroll.scrollbar(f, output_area);
        }

        if self.show_hint {
            let block = Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(theme::gold()))
                .title(Span::styled(" Hint ", Style::new().bold()))
                .padding(Padding::horizontal(1));
            f.render_widget(
                Paragraph::new(hint_lines)
                    .wrap(Wrap { trim: false })
                    .block(block),
                hint_area,
            );
        }
    }

    fn draw_contents(&mut self, f: &mut Frame, area: Rect) {
        let gate = self.gate();
        let dim = Style::new().fg(theme::dim());
        let title_width = if area.width >= 100 {
            let titles = self.course.chapters.iter();
            let titles = titles.filter(|t| !t.starts_with("Appendix"));
            titles.map(|t| t.chars().count()).max().unwrap_or(0)
        } else {
            0
        };
        let items: Vec<ListItem> = self
            .contents_items
            .iter()
            .map(|row| match *row {
                Row::Appendix => {
                    let arrow = if self.appendix_open { "▾" } else { "▸" };
                    ListItem::new(Line::from(vec![
                        Span::styled(
                            format!("{arrow} Appendix"),
                            Style::new().fg(theme::info()).bold(),
                        ),
                        Span::styled("  Rust by Example by topic, to look things up", dim),
                    ]))
                }
                Row::Chapter(c) if self.topic(c).is_some() => {
                    let arrow = if self.expanded.contains(&c) {
                        "▾"
                    } else {
                        "▸"
                    };
                    let topic = self.topic(c).unwrap_or_default();
                    let style = Style::new().fg(theme::info());
                    ListItem::new(Span::styled(format!("  {arrow} {topic}"), style))
                }
                Row::Chapter(c) => {
                    let steps: Vec<usize> = self.chapter_steps(c).collect();
                    let done = steps.iter().filter(|&&i| self.is_done(i)).count();
                    let left = self.minutes_left(steps.iter().copied());
                    let total: u32 = steps.iter().map(|&i| self.course.steps[i].minutes).sum();
                    let arrow = if self.expanded.contains(&c) {
                        "▾"
                    } else {
                        "▸"
                    };
                    let color = if left == 0 {
                        theme::good()
                    } else {
                        theme::accent()
                    };
                    let title = &self.course.chapters[c];
                    let mut spans = vec![Span::styled(
                        format!("{arrow} {title:<title_width$}  "),
                        Style::new().fg(color).bold(),
                    )];
                    spans.extend(bar(12, done, steps.len(), theme::good()));
                    spans.push(Span::styled(format!(" {done:>2}/{:<2}", steps.len()), dim));
                    // Stars earned, out of those the solved exercises could have had.
                    let earned: Vec<u32> = steps
                        .iter()
                        .filter_map(|&i| self.stats.stars(&self.course.steps[i].key()))
                        .collect();
                    if !earned.is_empty() {
                        let sum: u32 = earned.iter().sum();
                        spans.push(Span::styled(
                            format!("  ★ {sum}/{}", 3 * earned.len()),
                            Style::new().fg(theme::gold()),
                        ));
                    }
                    let time = match left {
                        0 => "  done".to_string(),
                        _ if left == total => format!("  {}", format_minutes(total)),
                        _ => format!("  {} left", format_minutes(left)),
                    };
                    spans.push(Span::styled(time, dim));
                    let updated = |&&i: &&usize| {
                        let key = self.course.steps[i].key();
                        self.stats.updated.contains(&key)
                    };
                    let new = steps.iter().filter(updated).count();
                    if new > 0 {
                        spans.push(Span::raw("  "));
                        spans.push(Span::styled(format!(" {new} NEW "), title::new_badge()));
                    }
                    ListItem::new(Line::from(spans))
                }
                Row::Step(i) => {
                    let step = &self.course.steps[i];
                    let locked = self.locked_by(gate, i);
                    let (mark, color) = if self.is_done(i) {
                        ("✓", theme::good())
                    } else if Some(i) == gate {
                        ("▶", theme::gold())
                    } else if !locked {
                        ("·", Color::Reset)
                    } else {
                        ("·", theme::dim())
                    };
                    let icon = match &step.kind {
                        StepKind::Read { .. } => "≡",
                        StepKind::Task(t) if t.is_milestone() => "◆",
                        StepKind::Task(_) => "✎",
                    };
                    let text_style = if locked { dim } else { Style::new() };
                    let here = if i == self.idx {
                        "  ← you are here"
                    } else {
                        ""
                    };
                    let milestone = matches!(&step.kind, StepKind::Task(t) if t.is_milestone());
                    let icon_style = if milestone && !locked {
                        Style::new().fg(theme::gold()).bold()
                    } else {
                        text_style
                    };
                    let key = step.key();
                    let mut spans = vec![
                        Span::styled(format!("   {mark} "), Style::new().fg(color)),
                        Span::styled(format!("{icon} "), icon_style),
                        Span::styled(step.title(), text_style),
                    ];
                    if self.is_done(i) && self.stats.stars(&key).is_some() {
                        spans.push(Span::raw("  "));
                        spans.push(stars(self.stats.stars(&key)));
                    }
                    spans.push(Span::styled(
                        format!("  {}", format_minutes(step.minutes)),
                        dim,
                    ));
                    if self.stats.updated.contains(&key) {
                        spans.push(Span::raw("  "));
                        spans.push(Span::styled(" NEW ", title::new_badge()));
                    }
                    spans.push(Span::styled(here, Style::new().fg(theme::info())));
                    ListItem::new(Line::from(spans))
                }
            })
            .collect();
        let steps = &self.course.steps;
        let counted = (0..steps.len()).filter(|&i| !steps[i].optional);
        let all: u32 = counted.clone().map(|i| steps[i].minutes).sum();
        let left = self.minutes_left(counted);
        let title = format!(
            " Contents · {} left of {} in all (rough estimates) ",
            format_minutes(left),
            format_minutes(all)
        );
        let list = List::new(items)
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .title(Span::styled(title, Style::new().bold())),
            )
            .highlight_style(
                Style::new()
                    .bg(theme::selected())
                    .add_modifier(Modifier::BOLD),
            );
        f.render_stateful_widget(list, area, &mut self.contents);
    }
}

/// A fingerprint of a page as shown: the book's text and our note.
fn page_version(kind: &StepKind) -> String {
    let StepKind::Read { file, note, .. } = kind else {
        return String::new();
    };
    let read = |p: &PathBuf| std::fs::read_to_string(p).unwrap_or_default();
    stats::fingerprint(&(read(file) + "\n" + &note.as_ref().map(read).unwrap_or_default()))
}

/// The line of a failed check to read first: the first compiler error, or the first failed test.
fn first_problem(output: &str) -> Option<String> {
    let mut lines = output.lines().map(str::trim);
    let error = lines
        .clone()
        .find(|l| l.starts_with("error[") || l.starts_with("error: "));
    let mut test = || lines.find_map(|l| l.strip_prefix("test ")?.strip_suffix(" ... FAILED"));
    let text = match error {
        Some(e) => e.to_string(),
        None => format!("the test `{}`", test()?),
    };
    Some(if text.chars().count() > 90 {
        text.chars().take(89).chain(['…']).collect()
    } else {
        text
    })
}

fn colour_output(text: &str) -> Vec<Line<'static>> {
    text.lines()
        .map(|l| {
            let t = l.trim_start();
            let color =
                if t.starts_with("✓") || t.starts_with("test result: ok") || t.ends_with("... ok")
                {
                    theme::good()
                } else if t.starts_with("error") || t.contains("panicked") || t.contains("FAILED") {
                    theme::bad()
                } else if t.starts_with("warning") {
                    theme::gold()
                } else if t.starts_with("── ") {
                    theme::accent()
                } else if t.starts_with("-->") || t.starts_with('|') || t.starts_with("= ") {
                    theme::cool()
                } else {
                    Color::Reset
                };
            Line::styled(l.to_string(), Style::new().fg(color))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Check;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::KeyEvent;
    use std::path::Path;
    use std::time::{Duration, Instant};

    fn app(name: &str) -> App {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut course = Course::load(&root).unwrap();
        // Never touch the learner's real progress file.
        course.progress_file =
            std::env::temp_dir().join(format!("rbe-test-{name}-{}.toml", std::process::id()));
        let _ = std::fs::remove_file(&course.progress_file);
        App::new(course)
    }

    fn press(app: &mut App, c: char) {
        app.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }

    fn screen(app: &mut App) -> String {
        let mut term = Terminal::new(TestBackend::new(110, 32)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        let buf = term.backend().buffer();
        (0..buf.area.height)
            .map(|y| {
                (0..buf.area.width)
                    .map(|x| buf[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn step_of(app: &App, name: &str) -> usize {
        app.course
            .steps
            .iter()
            .position(|s| s.key() == format!("exercise:{name}"))
            .unwrap()
    }

    fn step_key(app: &App, key: &str) -> usize {
        app.course
            .steps
            .iter()
            .position(|s| s.key() == key)
            .unwrap_or_else(|| panic!("no step {key}"))
    }

    /// Opens the contents and presses Enter on step `i`.
    fn open_from_contents(app: &mut App, i: usize) {
        press(app, 't');
        app.appendix_open = true;
        app.set_expanded(app.course.steps[i].chapter, true);
        let row = app
            .contents_items
            .iter()
            .position(|item| *item == Row::Step(i))
            .unwrap();
        app.contents.select(Some(row));
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    }

    #[test]
    fn contents_start_collapsed() {
        let mut app = app("collapse");
        press(&mut app, 't');
        // The topics of the appendix share one line.
        let topics = (0..app.course.chapters.len()).filter(|&c| app.topic(c).is_some());
        let chapters = app.course.chapters.len() - topics.count() + 1;
        let here = app.course.steps[app.idx].chapter;
        let in_here = app.chapter_steps(here).count();
        assert_eq!(app.contents_items.len(), chapters + in_here);
        // Enter on a collapsed heading expands it, and again collapses it.
        let row = app
            .contents_items
            .iter()
            .position(|r| *r == Row::Chapter(5))
            .unwrap();
        app.contents.select(Some(row));
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(
            app.contents_items
                .contains(&Row::Step(app.chapter_steps(5).next().unwrap()))
        );
        assert_eq!(app.selected_row(), Row::Chapter(5));
        press(&mut app, 'h');
        assert_eq!(app.contents_items.len(), chapters + in_here);
        // Every step has an estimate, and the course adds up to something sensible.
        assert!(app.course.steps.iter().all(|s| s.minutes > 0));
        println!("{}", screen(&mut app));
    }

    #[test]
    fn a_page_read_before_needs_no_scrolling() {
        let mut app = app("reread");
        let long = step_key(&app, "read:hello/print.md");
        app.enter(long);
        screen(&mut app);
        press(&mut app, 'n');
        assert_eq!(app.idx, long, "an unread page still needs scrolling");
        app.progress.done.insert(app.course.steps[long].key());
        press(&mut app, 'n');
        assert!(app.idx > long);
    }

    #[test]
    fn reading_ahead_is_allowed() {
        let mut app = app("ahead");
        let lesson = step_key(&app, "lesson:22_unsafe_memory/06_myvec.md");
        open_from_contents(&mut app, lesson);
        assert_eq!(app.screen, Screen::Step);
        assert_eq!(app.idx, lesson);
        // A book page far ahead opens too.
        let page = step_key(&app, "read:unsafe.md");
        open_from_contents(&mut app, page);
        assert_eq!(app.course.steps[app.idx].key(), "read:unsafe.md");
    }

    #[test]
    fn tasks_ahead_stay_locked() {
        let mut app = app("locked");
        let task = step_of(&app, "sp_deref1");
        assert!(app.locked(task));
        // The contents won't open it, and says what to finish first.
        let before = app.idx;
        open_from_contents(&mut app, task);
        assert_eq!(app.idx, before);
        assert!(app.message.as_ref().unwrap().0.contains("Locked: pass `"));
        // Reading the lesson before it and pressing n skips the exercise to the next lesson.
        app.screen = Screen::Step;
        app.enter(task - 1);
        screen(&mut app);
        press(&mut app, 'G');
        press(&mut app, 'n');
        assert!(
            app.idx > task,
            "landed on {}",
            app.course.steps[app.idx].key()
        );
        assert!(matches!(
            app.course.steps[app.idx].kind,
            StepKind::Read { .. }
        ));
        assert!(app.message.as_ref().unwrap().0.contains("Skipped"));
        // And p goes back past it, to the lesson.
        press(&mut app, 'p');
        assert_eq!(app.idx, task - 1);
    }

    #[test]
    fn appendix_is_one_line_at_the_end() {
        let mut app = app("appendix");
        app.screen = Screen::Step;
        press(&mut app, 't');
        press(&mut app, 'G');
        let closed = app.contents_items.len();
        assert_eq!(app.selected_row(), Row::Appendix);
        press(&mut app, 'l');
        assert!(app.contents_items.len() > closed + 20);
        press(&mut app, 'j');
        let Row::Chapter(topic) = app.selected_row() else {
            panic!("the topics come next")
        };
        press(&mut app, 'l');
        press(&mut app, 'j');
        assert_eq!(app.course.steps[app.idx].chapter, 0);
        assert!(matches!(app.selected_row(), Row::Step(_)));
        // Step, topic, appendix: h closes one level at a time.
        press(&mut app, 'h');
        assert_eq!(app.selected_row(), Row::Chapter(topic));
        press(&mut app, 'h');
        assert_eq!(app.selected_row(), Row::Appendix);
        assert_eq!(app.contents_items.len(), closed);
        assert!(
            app.course
                .steps
                .iter()
                .filter(|s| app.topic(s.chapter).is_some())
                .all(|s| s.optional)
        );
    }

    #[test]
    fn optional_chapter_does_not_gate() {
        let mut app = app("optional");
        assert!(app.course.steps.iter().any(|s| s.optional));
        // The exercises unlock one after the other.
        assert!(!app.locked(step_of(&app, "first_line")));
        assert!(app.locked(step_of(&app, "running_total")));
        // The exercises on the pages to look things up are always open.
        assert!(!app.locked(step_of(&app, "hello1")));
        assert!(!app.locked(step_of(&app, "print1")));
        // An optional project isn't, and it holds nobody up.
        let optional = |s: &crate::course::Step| {
            s.optional && matches!(&s.kind, StepKind::Task(t) if t.is_milestone())
        };
        let project = app.course.steps.iter().position(optional).unwrap();
        assert!(app.locked(project));
        let before: Vec<String> = app.course.steps[..project]
            .iter()
            .map(|s| s.key())
            .collect();
        app.progress.done.extend(before);
        assert!(!app.locked(project));
        assert_eq!(app.gate(), None);
    }

    #[test]
    fn reading_must_reach_the_end_before_next() {
        let mut app = app("read");
        assert_eq!(app.idx, 0);
        screen(&mut app);
        if app.page_scroll.max > 0 {
            press(&mut app, 'n');
            assert_eq!(app.idx, 0, "n must not advance before the end of the page");
            assert!(app.message.as_ref().unwrap().0.contains("Read to the end"));
        }
        press(&mut app, 'G');
        press(&mut app, 'n');
        assert_eq!(app.idx, 1);
        assert!(app.is_done(0));
    }

    #[test]
    fn exercise_must_pass_before_next() {
        let mut app = app("exercise");
        let i = step_of(&app, "print1");
        app.enter(i);
        press(&mut app, 'n');
        assert_eq!(app.idx, i);
        assert!(app.message.as_ref().unwrap().0.contains("Submit"));
        // The contents view opens.
        press(&mut app, 't');
        assert!(app.screen == Screen::Contents);
    }

    #[test]
    fn submit_records_the_result() {
        // The learner may be working on this very file, so only check that the outcome and the
        // progress agree, not whether it passes.
        let mut app = app("submit");
        let i = step_of(&app, "print1");
        app.enter(i);
        press(&mut app, 's');
        assert!(app.checking.is_some());
        let start = Instant::now();
        while app.checking.is_some() && start.elapsed() < Duration::from_secs(300) {
            std::thread::sleep(Duration::from_millis(50));
            app.tick();
        }
        let ok = app.output.as_ref().expect("check finished").ok;
        assert_eq!(app.is_done(i), ok);
        assert_eq!(app.fails(), u32::from(!ok));
        println!("{}", screen(&mut app));
    }

    #[test]
    fn solutions_pass_the_check() {
        let app = app("solution");
        let StepKind::Task(ex) = &app.course.steps[step_of(&app, "print1")].kind else {
            unreachable!()
        };
        let mut ex = ex.clone();
        ex.name = "print1_sol".into();
        let result = check::check(&app.course.root, &ex);
        assert!(result.ok, "{}", result.output);
    }

    #[test]
    fn screens_render() {
        let mut app = app("render");
        let read = screen(&mut app);
        assert!(read.contains("Rust by Example"), "{read}");
        println!("{read}\n");
        let i = app
            .course
            .steps
            .iter()
            .position(|s| s.key() == "read:hello/print.md")
            .unwrap();
        app.enter(i);
        println!("{}\n", screen(&mut app));
        app.enter(step_of(&app, "fmt1"));
        press(&mut app, 'h');
        let ex = screen(&mut app);
        assert!(ex.contains("Exercise fmt1"), "{ex}");
        assert!(ex.contains("Hint"), "{ex}");
        println!("{ex}\n");
        press(&mut app, 't');
        println!("{}", screen(&mut app));
    }

    #[test]
    fn every_book_page_and_exercise_renders() {
        let mut app = app("all-pages");
        for i in 0..app.course.steps.len() {
            app.enter(i);
            let text = screen(&mut app);
            assert!(!text.contains("⚠ rbe couldn't read"), "step {i}: {text}");
            if matches!(app.course.steps[i].kind, StepKind::Read { .. }) {
                assert!(!app.page.is_empty(), "step {i} rendered nothing");
            }
        }
    }

    #[test]
    fn tables_line_up_and_fit() {
        let md = "| a | long heading |\n| --- | --- |\n| `code` | x |\n| b | y |\n";
        let text: Vec<String> = markdown::render(md).iter().map(|l| l.to_string()).collect();
        assert_eq!(
            text,
            [
                "a    │ long heading",
                "─────┼─────────────",
                "code │ x",
                "b    │ y"
            ]
        );
        // The rule under a heading row is as wide as the table: it must fit on a page.
        let mut app = app("tables");
        for i in 0..app.course.steps.len() {
            if matches!(app.course.steps[i].kind, StepKind::Read { .. }) {
                app.enter(i);
                for l in app.page.iter().filter(|l| l.to_string().contains("─┼─")) {
                    let key = app.course.steps[i].key();
                    assert!(l.width() <= READ_WIDTH as usize - 4, "{key}: {}", l.width());
                }
            }
        }
    }

    #[test]
    fn notes_wrap_the_book_page() {
        let mut app = app("notes");
        let enums = step_key(&app, "read:custom_types/enum.md");
        app.enter(enums);
        let text: Vec<String> = app.page.iter().map(|l| l.to_string()).collect();
        let find = |s: &str| {
            text.iter()
                .position(|l| l.contains(s))
                .unwrap_or_else(|| panic!("no {s:?} in the page"))
        };
        let idea = find("Before you read");
        let book = find("━━ Rust by Example ━━");
        let page = find("enum WebEvent");
        let why = find("When to use it, C, and why");
        assert!(idea < book && book < page && page < why);
        assert!(!text.iter().any(|l| l.contains("<!--")));
        // A page without a note is shown as it always was.
        let plain = step_key(&app, "read:hello/comment.md");
        app.enter(plain);
        assert!(!app.page.iter().any(|l| l.to_string().contains("━━")));
    }

    #[test]
    fn only_the_cuda_chapter_needs_an_nvidia_gpu() {
        let app = app("any-hardware");
        for step in &app.course.steps {
            if let StepKind::Task(t) = &step.kind {
                let cuda = matches!(&t.check, Check::Milestone { crate_name, .. } if crate_name == "rbe-gpu");
                assert!(!cuda || step.optional, "{} must be optional", t.name);
            }
        }
    }

    #[test]
    fn markdown_hides_mdbook_lines_and_numbers_links() {
        let md = "# T\n\nSee [the docs](https://x.y) and [again](https://x.y).\n\n```rust,editable\n# fn hidden() {}\nfn main() {}\n```\n";
        let text: Vec<String> = markdown::render(md).iter().map(|l| l.to_string()).collect();
        let all = text.join("\n");
        assert!(!all.contains("hidden"), "{all}");
        assert!(all.contains("fn main"), "{all}");
        assert!(
            all.contains("the docs[1]") && all.contains("again[1]"),
            "{all}"
        );
        assert!(all.contains("[1] https://x.y"), "{all}");
    }
}

/// Renders the real drawing buffer of a few tutor screens to SVG for the README.
/// Run with: `cargo test -- --ignored screenshots` (writes to ../docs/screenshots/).
#[cfg(test)]
mod screenshots {
    use super::tests_support::*;
    use super::*;
    use ratatui::buffer::Buffer;
    use ratatui::crossterm::event::KeyEvent;
    use std::fmt::Write as _;
    use std::path::Path;

    const CW: f64 = 8.4; // cell width at 14px
    const CH: f64 = 18.0; // cell height

    fn rgb(c: Color, fg: bool) -> String {
        if let Color::Rgb(r, g, b) = c {
            return format!("#{r:02x}{g:02x}{b:02x}");
        }
        match c {
            Color::Reset => {
                if fg {
                    "#d4d4d8"
                } else {
                    "#18181b"
                }
            }
            Color::Black => "#18181b",
            Color::Red => "#f87171",
            Color::Green => "#4ade80",
            Color::Yellow => "#facc15",
            Color::Blue => "#60a5fa",
            Color::Magenta => "#c084fc",
            Color::Cyan => "#22d3ee",
            Color::Gray => "#a1a1aa",
            Color::DarkGray => "#52525b",
            Color::LightRed => "#fca5a5",
            Color::LightGreen => "#86efac",
            Color::LightYellow => "#fde68a",
            Color::LightBlue => "#93c5fd",
            Color::LightMagenta => "#f0abfc",
            Color::LightCyan => "#67e8f9",
            Color::White => "#fafafa",
            _ => "#d4d4d8",
        }
        .to_string()
    }

    fn esc(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    fn svg(buf: &Buffer) -> String {
        let (w, h) = (buf.area.width, buf.area.height);
        let (pw, ph) = (w as f64 * CW + 24.0, h as f64 * CH + 48.0);
        let mut out = String::new();
        let _ = write!(
            out,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{pw}" height="{ph}" viewBox="0 0 {pw} {ph}" font-family="ui-monospace, 'JetBrains Mono', 'DejaVu Sans Mono', Menlo, Consolas, monospace" font-size="14">
<rect width="100%" height="100%" rx="10" fill="#18181b"/>
<circle cx="20" cy="16" r="6" fill="#f87171"/><circle cx="40" cy="16" r="6" fill="#facc15"/><circle cx="60" cy="16" r="6" fill="#4ade80"/>
<g transform="translate(12 34)">
"##
        );
        for y in 0..h {
            let mut x = 0;
            while x < w {
                let cell = &buf[(x, y)];
                let (fg, bg, m) = (cell.fg, cell.bg, cell.modifier);
                let start = x;
                let mut text = String::new();
                while x < w {
                    let c = &buf[(x, y)];
                    if c.fg != fg || c.bg != bg || c.modifier != m {
                        break;
                    }
                    text.push_str(c.symbol());
                    x += 1;
                }
                let (px, py) = (start as f64 * CW, y as f64 * CH);
                let len = (x - start) as f64 * CW;
                if bg != Color::Reset {
                    let _ = writeln!(
                        out,
                        r#"<rect x="{px}" y="{py}" width="{len}" height="{CH}" fill="{}"/>"#,
                        rgb(bg, false)
                    );
                }
                if text.trim().is_empty() {
                    continue;
                }
                let mut attrs = format!(r#"fill="{}""#, rgb(fg, true));
                if m.contains(Modifier::BOLD) {
                    attrs.push_str(r#" font-weight="bold""#);
                }
                if m.contains(Modifier::ITALIC) {
                    attrs.push_str(r#" font-style="italic""#);
                }
                if m.contains(Modifier::UNDERLINED) {
                    attrs.push_str(r#" text-decoration="underline""#);
                }
                let _ = writeln!(
                    out,
                    r#"<text x="{px}" y="{}" textLength="{len}" lengthAdjust="spacingAndGlyphs" xml:space="preserve" {attrs}>{}</text>"#,
                    py + CH * 0.75,
                    esc(&text)
                );
            }
        }
        out.push_str("</g>\n</svg>\n");
        out
    }

    fn shot(app: &mut App, name: &str) {
        let buf = render(app, 110, 34);
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/screenshots");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{name}.svg")), svg(&buf)).unwrap();
    }

    fn key(app: &mut App, code: KeyCode) {
        app.on_key(KeyEvent::new(code, KeyModifiers::NONE));
    }

    fn submit_and_wait(app: &mut App) {
        key(app, KeyCode::Char('s'));
        while app.checking.is_some() {
            std::thread::sleep(std::time::Duration::from_millis(50));
            app.tick();
        }
    }

    #[test]
    #[ignore = "writes README screenshots"]
    fn screenshots() {
        let mut app = test_app("shots");

        // 1. Reading a page, part-way down, on a code example.
        app.enter(step(&app, "lesson:4_ownership/03_moving.md"));
        render(&mut app, 110, 34);
        app.page_scroll.pos = 44;
        shot(&mut app, "1-read");

        // 2. An exercise with its hint open.
        app.enter(step(&app, "exercise:move_to_file"));
        key(&mut app, KeyCode::Char('h'));
        shot(&mut app, "2-exercise-hint");

        // 3. A failed submit: a borrow-checker error from chapter 4.
        app.enter(step(&app, "exercise:too_many_loans"));
        submit_and_wait(&mut app);
        shot(&mut app, "3-submit-failed");

        // 4. A passing submit: the real check output of the reference solution.
        let i = step(&app, "exercise:lend_it");
        app.enter(i);
        let StepKind::Task(ex) = &app.course.steps[i].kind else {
            unreachable!()
        };
        let mut sol = ex.clone();
        sol.name = "lend_it_sol".into();
        sol.files = sol.solutions.clone();
        sol.check = crate::course::Check::Exercise {
            test: false,
            hidden: false,
        };
        let result = check::check(&app.course.root, &sol);
        assert!(result.ok);
        app.progress.done.insert(app.course.steps[i].key());
        app.output_lines = colour_output(&result.output);
        app.output = Some(result);
        app.focus_output = true;
        app.message = Some(("✓ Passed! Press n to continue.".into(), Color::Green));
        shot(&mut app, "4-submit-passed");

        // 5. The contents, with the first chapter done.
        for j in 0..step(&app, "exercise:chapter3_mix") {
            app.progress.done.insert(app.course.steps[j].key());
        }
        app.enter(step(&app, "lesson:3_several_files/04_from_file_to_file.md"));
        key(&mut app, KeyCode::Char('t'));
        shot(&mut app, "5-contents");
        key(&mut app, KeyCode::Esc);
        app.screen = Screen::Step;

        // The title, results and stats of a made-up run: nothing here is the learner's.
        for (j, fails) in [0, 4, 1, 0, 7].into_iter().enumerate() {
            let tasks = (0..app.course.steps.len()).filter(|&i| {
                matches!(app.course.steps[i].kind, StepKind::Task(_)) && app.is_done(i)
            });
            let key = app.course.steps[tasks.skip(j).step_by(3).next().unwrap()].key();
            app.stats.begin(&key);
            let attempt = app.stats.attempt_mut(&key).unwrap();
            (attempt.fails, attempt.seconds) = (fails, 140 + 95 * fails);
            app.stats.clear(&key, stats::today() - j as i64, fails < 2);
        }
        key(&mut app, KeyCode::Char('t'));
        shot(&mut app, "5-contents");
        key(&mut app, KeyCode::Char('q'));
        shot(&mut app, "10-leave");
        key(&mut app, KeyCode::Esc);
        key(&mut app, KeyCode::Esc);
        let copy = save_tests::Copy::new("title-shot");
        save_tests::older_progress(&copy, "exercise:derives");
        let mut saved = copy.open();
        save_tests::choose(&mut saved, Entry::Slot(2));
        saved.show_title();
        save_tests::choose(&mut saved, Entry::Slot(1));
        saved.show_title();
        saved.born -= std::time::Duration::from_millis(2500);
        shot(&mut saved, "0-title");
        app.screen = Screen::Stats;
        shot(&mut app, "9-stats");
        app.screen = Screen::Step;
        let i = step(&app, "exercise:lend_it");
        app.progress.done.remove("exercise:lend_it");
        app.output = None;
        app.enter(i);
        app.count(std::time::Duration::from_secs(252));
        app.attempt_mut().unwrap().fails = 1;
        app.passed(true);
        app.results.as_mut().unwrap().since -= std::time::Duration::from_millis(2400);
        shot(&mut app, "8-results");
        app.results = None;

        app.message = None;

        // 6. The boxes on a page of the rebuilt chapters.
        app.enter(step(&app, "lesson:4_ownership/05_borrowing.md"));
        render(&mut app, 110, 34);
        app.page_scroll.pos = 40.min(app.page_scroll.max);
        shot(&mut app, "6-lesson");

        // 7. A capstone milestone: the tiled matmul kernel, scrolled to the learner's TODO.
        app.enter(step(&app, "milestone:gpu_m5"));
        key(&mut app, KeyCode::Char('h'));
        render(&mut app, 110, 34);
        let src = std::fs::read_to_string(app.exercise_file().unwrap()).unwrap();
        let line = src
            .lines()
            .position(|l| l.contains("matmul_tiled"))
            .unwrap_or(0);
        app.source_scroll.pos = line.saturating_sub(2).min(app.source_scroll.max);
        shot(&mut app, "7-milestone");
    }
}

#[cfg(test)]
mod tests_support {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use std::path::Path;

    pub fn test_app(name: &str) -> App {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut course = Course::load(&root).unwrap();
        course.progress_file =
            std::env::temp_dir().join(format!("rbe-test-{name}-{}.toml", std::process::id()));
        let _ = std::fs::remove_file(&course.progress_file);
        App::new(course)
    }

    pub fn render(app: &mut App, w: u16, h: u16) -> Buffer {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        term.backend().buffer().clone()
    }

    pub fn step(app: &App, key: &str) -> usize {
        app.course
            .steps
            .iter()
            .position(|s| s.key() == key)
            .unwrap()
    }
}
