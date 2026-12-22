//! The tutor's state machine: read a page → try the exercise → submit → next.

use crate::check::{self, CheckResult};
use crate::course::{Course, Progress, StepKind, format_minutes, split_note};
use crate::markdown;
use crate::reset;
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
use std::time::SystemTime;

const READ_WIDTH: u16 = 100;
const SPINNER: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
/// Failed submits before the solution can be shown.
const SOLUTION_AFTER: u32 = 3;

pub enum Action {
    None,
    Quit,
    Edit(PathBuf),
}

#[derive(Debug, PartialEq)]
enum Screen {
    Step,
    Contents,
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
    fails: u32,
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
}

/// A row of the contents: a chapter heading or one of its steps.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Row {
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
            fails: 0,
            checking: None,
            confirm_reset: false,
            file_idx: 0,
            tick: 0,
            contents: ListState::default(),
            contents_items: Vec::new(),
            expanded: BTreeSet::new(),
        };
        let resume = app
            .progress
            .at
            .as_ref()
            .and_then(|key| app.course.steps.iter().position(|s| &s.key() == key))
            .filter(|&i| !app.locked(i))
            .or_else(|| (0..app.course.steps.len()).find(|&i| !app.is_done(i) && !app.locked(i)))
            .unwrap_or(app.course.steps.len() - 1);
        app.enter(resume);
        app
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
        matches!(self.course.steps[i].kind, StepKind::Task(_)) && gate.is_some_and(|g| i > g)
    }

    /// "finish `name` first", naming the task that gates the rest.
    fn gate_message(&self, what: &str) -> String {
        match self.gate().map(|g| &self.course.steps[g].kind) {
            Some(StepKind::Task(t)) => format!("{what}: pass `{}` first.", t.name),
            _ => format!("{what}."),
        }
    }

    fn save(&mut self) {
        if let Err(e) = self.progress.save(&self.course.progress_file) {
            self.message = Some((format!("couldn't save progress: {e}"), Color::Red));
        }
    }

    fn enter(&mut self, idx: usize) {
        self.idx = idx;
        self.progress.at = Some(self.course.steps[idx].key());
        self.save();
        self.page_scroll = Scroll::default();
        self.source_scroll = Scroll::default();
        self.output = None;
        self.output_lines.clear();
        self.output_scroll = Scroll::default();
        self.focus_output = false;
        self.show_hint = false;
        self.show_solution = false;
        self.fails = 0;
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
                        Color::Yellow,
                    ));
                    return;
                }
                let key = self.course.steps[self.idx].key();
                self.progress.done.insert(key);
            }
            StepKind::Task(_) => {
                if !self.is_done(self.idx) {
                    self.message = Some((
                        "Submit a passing solution first: press s to check your work.".into(),
                        Color::Yellow,
                    ));
                    return;
                }
            }
        }
        if last {
            self.save();
            self.message = Some(("🎉 You reached the end of the course!".into(), Color::Green));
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
                    self.message = Some((self.gate_message(&what), Color::Yellow));
                }
            }
            None => {
                self.save();
                self.message = Some((
                    self.gate_message("The rest of the course is locked"),
                    Color::Yellow,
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
        self.checking = Some(rx);
        self.show_solution = false;
        self.load_source();
        self.message = None;
    }

    /// Called every loop iteration: collect a finished check, notice edits made in another window.
    pub fn tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if let Some(rx) = &self.checking
            && let Ok(result) = rx.try_recv()
        {
            self.checking = None;
            if result.ok {
                self.progress.done.insert(self.course.steps[self.idx].key());
                self.save();
                self.message = Some(("✓ Passed! Press n to continue.".into(), Color::Green));
            } else {
                self.fails += 1;
                let extra = if self.fails == SOLUTION_AFTER {
                    " The solution is now available with v."
                } else {
                    ""
                };
                self.message = Some((
                    format!("✗ Not yet: see the output below.{extra}"),
                    Color::Red,
                ));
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
                self.load_source();
                self.message = Some(("File changed. Press s to submit it.".into(), Color::Cyan));
            }
        }
    }

    pub fn after_edit(&mut self) {
        self.load_source();
        self.message = Some((
            "Back from the editor. Press s to submit.".into(),
            Color::Cyan,
        ));
    }

    // ───────────────────────── keys ─────────────────────────

    pub fn on_key(&mut self, key: KeyEvent) -> Action {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Action::Quit;
        }
        if self.screen == Screen::Contents {
            return self.contents_key(key);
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
            KeyCode::Char('q') | KeyCode::Esc => return Action::Quit,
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
            KeyCode::Char('h') => self.show_hint = !self.show_hint,
            KeyCode::Tab => {
                if self.output.is_some() {
                    self.focus_output = !self.focus_output;
                }
            }
            KeyCode::Char('r') => self.reset_key(confirming),
            KeyCode::Char('o') => self.next_file(),
            KeyCode::Char('v') => {
                if self.is_done(self.idx) || self.fails >= SOLUTION_AFTER || self.show_solution {
                    self.show_solution = !self.show_solution;
                    self.source_scroll = Scroll::default();
                    self.focus_output = false;
                    self.load_source();
                } else {
                    self.message = Some((
                        format!(
                            "The solution unlocks after {SOLUTION_AFTER} failed submits ({} so far). Try the hint (h) first.",
                            self.fails
                        ),
                        Color::Yellow,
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
                Color::Yellow,
            ));
            return;
        }
        match reset::reset(&self.course.root, &rel) {
            Ok(backup) => {
                self.show_solution = false;
                self.output = None;
                self.output_lines.clear();
                self.focus_output = false;
                self.source_scroll = Scroll::default();
                self.load_source();
                self.message = Some(match backup {
                    Some(b) => (
                        format!("Reset. Your previous version is in {}.", b.display()),
                        Color::Cyan,
                    ),
                    None => (
                        "Already the original: nothing to reset.".into(),
                        Color::Cyan,
                    ),
                });
            }
            Err(e) => self.message = Some((format!("Couldn't reset: {e}"), Color::Red)),
        }
    }

    /// Opens the contents with only the current chapter expanded, the current step selected.
    fn open_contents(&mut self) {
        let chapter = self.course.steps[self.idx].chapter;
        self.expanded = BTreeSet::from([chapter]);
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
            KeyCode::Right | KeyCode::Char('l') => {
                if let Row::Chapter(c) = self.selected_row() {
                    self.set_expanded(c, true);
                }
            }
            KeyCode::Left | KeyCode::Char('h') => {
                let c = match self.selected_row() {
                    Row::Chapter(c) => c,
                    Row::Step(i) => self.course.steps[i].chapter,
                };
                self.set_expanded(c, false);
            }
            KeyCode::Enter => match self.selected_row() {
                Row::Chapter(c) => {
                    let open = !self.expanded.contains(&c);
                    self.set_expanded(c, open);
                }
                Row::Step(i) => {
                    if self.locked(i) {
                        self.message = Some((self.gate_message("Locked"), Color::Yellow));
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
        let [header, body, message, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(f.area());

        let total = self.course.steps.len();
        let done = (0..total).filter(|&i| self.is_done(i)).count();
        let chapter_idx = self.course.steps[self.idx].chapter;
        let chapter = &self.course.chapters[chapter_idx];
        let this_step = format_minutes(self.course.steps[self.idx].minutes);
        let chapter_left = match self.minutes_left(self.chapter_steps(chapter_idx)) {
            0 => "done".to_string(),
            m => format!("{} left", format_minutes(m)),
        };
        let course_left = format_minutes(self.minutes_left(0..total));
        let pos = format!("· {}/{total} · {}%", self.idx + 1, done * 100 / total);
        // As much as fits next to the chapter title, longest first.
        let room = (header.width as usize).saturating_sub(chapter.chars().count() + 14);
        let status = [
            format!("{pos} · step {this_step} · chapter {chapter_left} · all {course_left} left"),
            format!("{pos} · chapter {chapter_left} · all {course_left} left"),
            format!("{pos} · all {course_left} left"),
            pos.clone(),
        ]
        .into_iter()
        .find(|s| s.chars().count() <= room)
        .unwrap_or(pos);
        f.render_widget(
            Line::from(vec![
                Span::styled(
                    " rbe-lings ",
                    Style::new().fg(Color::Black).bg(Color::Magenta).bold(),
                ),
                Span::styled(format!(" {chapter} "), Style::new().bold()),
                Span::styled(status, Style::new().fg(Color::DarkGray)),
            ]),
            header,
        );

        match self.screen {
            Screen::Contents => self.draw_contents(f, body),
            Screen::Step => match self.course.steps[self.idx].kind {
                StepKind::Read { .. } => self.draw_read(f, body),
                StepKind::Task(_) => self.draw_exercise(f, body),
            },
        }

        if let Some((msg, color)) = &self.message {
            f.render_widget(
                Line::styled(format!(" {msg}"), Style::new().fg(*color).bold()),
                message,
            );
        }
        f.render_widget(self.keys_line(), footer);
    }

    fn keys_line(&self) -> Line<'static> {
        let key = |k: &str, what: &str, on: bool| {
            let (ks, ws) = if on {
                (
                    Style::new().fg(Color::Cyan).bold(),
                    Style::new().fg(Color::Gray),
                )
            } else {
                (
                    Style::new().fg(Color::DarkGray),
                    Style::new().fg(Color::DarkGray),
                )
            };
            vec![
                Span::styled(format!(" {k}"), ks),
                Span::styled(format!(" {what} "), ws),
            ]
        };
        let mut spans = Vec::new();
        match (&self.screen, &self.course.steps[self.idx].kind) {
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
            }
            (Screen::Step, StepKind::Task(t)) => {
                let solvable = self.is_done(self.idx) || self.fails >= SOLUTION_AFTER;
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
            .border_style(Style::new().fg(Color::DarkGray))
            .title(Line::from(vec![
                Span::styled(" ≡ ", Style::new().fg(Color::Cyan)),
                Span::styled(format!("{title} "), Style::new().bold()),
                if read {
                    Span::styled("✓ read ", Style::new().fg(Color::Green))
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
                format!("{} checking… ", SPINNER[self.tick % SPINNER.len()]),
                Style::new().fg(Color::Yellow),
            )
        } else if self.is_done(self.idx) {
            Span::styled("✓ passed ", Style::new().fg(Color::Green).bold())
        } else if self.output.is_some() {
            Span::styled("✗ not passing yet ", Style::new().fg(Color::Red).bold())
        } else {
            Span::styled("not submitted ", Style::new().fg(Color::DarkGray))
        };
        let focus = |on: bool| Style::new().fg(if on { Color::Cyan } else { Color::DarkGray });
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
                    Style::new().fg(Color::DarkGray),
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
                        .fg(if ok { Color::Green } else { Color::Reset }),
                ));
            let inner = out_block.inner(output_area);
            let lines = if self.checking.is_some() {
                vec![Line::from("cargo build → test → clippy → run …")]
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
                .border_style(Style::new().fg(Color::Yellow))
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
        let dim = Style::new().fg(Color::DarkGray);
        let items: Vec<ListItem> = self
            .contents_items
            .iter()
            .map(|row| match *row {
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
                    let time = if left == 0 {
                        format!("  {done}/{} ✓", steps.len())
                    } else if left == total {
                        format!("  {} steps · {}", steps.len(), format_minutes(total))
                    } else {
                        format!("  {done}/{} · {} left", steps.len(), format_minutes(left))
                    };
                    let color = if left == 0 {
                        Color::Green
                    } else {
                        Color::Magenta
                    };
                    ListItem::new(Line::from(vec![
                        Span::styled(
                            format!("{arrow} {}", self.course.chapters[c]),
                            Style::new().fg(color).bold(),
                        ),
                        Span::styled(time, dim),
                    ]))
                }
                Row::Step(i) => {
                    let step = &self.course.steps[i];
                    let locked = self.locked_by(gate, i);
                    let (mark, color) = if self.is_done(i) {
                        ("✓", Color::Green)
                    } else if Some(i) == gate {
                        ("▶", Color::Yellow)
                    } else if !locked {
                        ("·", Color::Reset)
                    } else {
                        ("·", Color::DarkGray)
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
                    ListItem::new(Line::from(vec![
                        Span::styled(format!("   {mark} "), Style::new().fg(color)),
                        Span::raw(format!("{icon} ")),
                        Span::styled(step.title(), text_style),
                        Span::styled(format!("  {}", format_minutes(step.minutes)), dim),
                        Span::styled(here, Style::new().fg(Color::Cyan)),
                    ]))
                }
            })
            .collect();
        let total = self.course.steps.len();
        let all: u32 = self.course.steps.iter().map(|s| s.minutes).sum();
        let left = self.minutes_left(0..total);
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
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            );
        f.render_stateful_widget(list, area, &mut self.contents);
    }
}

fn colour_output(text: &str) -> Vec<Line<'static>> {
    text.lines()
        .map(|l| {
            let t = l.trim_start();
            let color =
                if t.starts_with("✓") || t.starts_with("test result: ok") || t.ends_with("... ok")
                {
                    Color::Green
                } else if t.starts_with("error") || t.contains("panicked") || t.contains("FAILED") {
                    Color::Red
                } else if t.starts_with("warning") {
                    Color::Yellow
                } else if t.starts_with("── ") {
                    Color::Magenta
                } else if t.starts_with("-->") || t.starts_with('|') || t.starts_with("= ") {
                    Color::Blue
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
        let chapters = app.course.chapters.len();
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
        screen(&mut app);
        press(&mut app, 'n');
        assert_eq!(app.idx, 0, "an unread page still needs scrolling");
        app.progress.done.insert(app.course.steps[0].key());
        press(&mut app, 'n');
        assert_eq!(app.idx, 1);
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
    fn optional_chapter_does_not_gate() {
        let mut app = app("optional");
        // Nothing passed, the primer's exercises included: the first exercise of chapter 00 is
        // open anyway, and the one after it isn't.
        assert!(app.course.steps.iter().any(|s| s.optional));
        assert!(!app.locked(step_of(&app, "hello1")));
        assert!(app.locked(step_of(&app, "print1")));
        let hello1 = step_of(&app, "hello1");
        app.progress.done.insert(app.course.steps[hello1].key());
        assert!(!app.locked(step_of(&app, "print1")));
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
        assert_eq!(app.fails, u32::from(!ok));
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

    fn rgb(c: Color, fg: bool) -> &'static str {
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
        app.enter(step(&app, "read:hello/print.md"));
        render(&mut app, 110, 34);
        app.page_scroll.pos = 12;
        shot(&mut app, "1-read");

        // 2. An exercise with its hint open.
        app.enter(step(&app, "exercise:fmt1"));
        key(&mut app, KeyCode::Char('h'));
        shot(&mut app, "2-exercise-hint");

        // 3. A failed submit: a borrow-checker error from the scoping chapter.
        app.enter(step(&app, "exercise:borrow3"));
        submit_and_wait(&mut app);
        shot(&mut app, "3-submit-failed");

        // 4. A passing submit: the real check output of the reference solution.
        let i = step(&app, "exercise:structs1");
        app.enter(i);
        let StepKind::Task(ex) = &app.course.steps[i].kind else {
            unreachable!()
        };
        let mut sol = ex.clone();
        sol.name = "structs1_sol".into();
        let result = check::check(&app.course.root, &sol);
        assert!(result.ok);
        app.progress.done.insert(app.course.steps[i].key());
        app.output_lines = colour_output(&result.output);
        app.output = Some(result);
        app.focus_output = true;
        app.message = Some(("✓ Passed! Press n to continue.".into(), Color::Green));
        shot(&mut app, "4-submit-passed");

        // 5. The contents, with the first chapter done.
        for j in 0..step(&app, "exercise:bindings4") {
            app.progress.done.insert(app.course.steps[j].key());
        }
        app.enter(step(&app, "read:primitives/tuples.md"));
        key(&mut app, KeyCode::Char('t'));
        shot(&mut app, "5-contents");
        key(&mut app, KeyCode::Esc);
        app.screen = Screen::Step;

        // 6. A lesson of our own (chapters 21-30), on a code example.
        app.enter(step(&app, "lesson:22_unsafe_memory/06_myvec.md"));
        render(&mut app, 110, 34);
        app.page_scroll.pos = 20.min(app.page_scroll.max);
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
