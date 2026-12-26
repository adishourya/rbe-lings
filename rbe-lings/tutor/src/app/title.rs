//! The first screen: carry on, practise something again, or pick a save.

use super::widgets::{bar, centered, crab};
use super::{Action, App, Screen};
use crate::course::{Progress, StepKind};
use crate::save::SLOTS;
use crate::stats::{self, Stats};
use crate::theme;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

const LOGO: [&str; 3] = [
    "█▀█ █ █ █▀▀ ▀█▀   █▀▄ █ █   █▀▀ ▀▄▀ █▀█ █▄ ▄█ █▀█ █   █▀▀",
    "█▀▄ █ █ ▀▀█  █    █▀▄ ▀█▀   █▀▀ ▄▀▄ █▀█ █ ▀ █ █▀▀ █   █▀▀",
    "▀ ▀ ▀▀▀ ▀▀▀  ▀    ▀▀   ▀    ▀▀▀ ▀ ▀ ▀ ▀ ▀   ▀ ▀   ▀▀▀ ▀▀▀",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Entry {
    Continue,
    /// Do an exercise again that was hard some days ago.
    Practise(usize),
    Slot(usize),
    /// The state of the sync with other computers; choosing it syncs.
    Sync,
    Stats,
    Quit,
}

impl App {
    pub fn show_title(&mut self) {
        self.save();
        self.count_unsent();
        self.title_entries = [Entry::Continue]
            .into_iter()
            .chain(self.practice().map(Entry::Practise))
            .chain(
                (1..=SLOTS)
                    .filter(|_| self.saves.is_some())
                    .map(Entry::Slot),
            )
            .chain(self.saves.is_some().then_some(Entry::Sync))
            .chain([Entry::Stats, Entry::Quit])
            .collect();
        self.title_row = 0;
        self.confirm_delete = None;
        self.screen = Screen::Title;
    }

    /// The exercise most worth practising again today, if any.
    fn practice(&self) -> Option<usize> {
        let today = stats::today();
        (0..self.course.steps.len())
            .filter(|&i| {
                let step = &self.course.steps[i];
                // Milestones share files with each other, so resetting one could undo another.
                matches!(&step.kind, StepKind::Task(t) if !t.is_milestone())
                    && self.is_done(i)
                    && self.stats.due(&step.key(), today)
            })
            .max_by_key(|&i| {
                let last = self
                    .stats
                    .task(&self.course.steps[i].key())
                    .and_then(|t| t.last.as_ref());
                last.map_or((false, 0), |a| (a.peeked, a.fails))
            })
    }

    pub(super) fn title_key(&mut self, key: KeyEvent) -> Action {
        let confirming = self.confirm_delete.take();
        self.message = None;
        let last = self.title_entries.len() - 1;
        let entry = self.title_entries[self.title_row];
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return Action::Quit,
            KeyCode::Down | KeyCode::Char('j') => self.title_row = (self.title_row + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => self.title_row = self.title_row.saturating_sub(1),
            KeyCode::Char('t') => {
                self.resume();
                self.open_contents();
            }
            KeyCode::Char('x') | KeyCode::Delete => {
                if let Entry::Slot(slot) = entry {
                    self.delete_slot(slot, confirming == Some(slot));
                }
            }
            KeyCode::Enter | KeyCode::Right | KeyCode::Char('n' | 'l') => match entry {
                Entry::Continue => self.resume(),
                Entry::Practise(i) => self.practise(i),
                Entry::Slot(slot) => self.open_slot(slot),
                Entry::Sync => self.sync_chosen(),
                Entry::Stats => self.screen = Screen::Stats,
                Entry::Quit => return Action::Quit,
            },
            _ => {}
        }
        Action::None
    }

    fn resume(&mut self) {
        self.screen = Screen::Step;
        self.touch();
    }

    fn practise(&mut self, i: usize) {
        self.screen = Screen::Step;
        self.enter(i);
        self.reset_file();
        if self.message.as_ref().is_some_and(|m| m.1 == theme::bad()) {
            return; // the reset failed, and says why
        }
        self.message = Some((
            "Fresh copy, same exercise. Your earlier solution is in your save.".into(),
            theme::info(),
        ));
    }

    fn open_slot(&mut self, slot: usize) {
        let Some(saves) = &mut self.saves else {
            return;
        };
        if slot == saves.active {
            return self.resume();
        }
        if self.checking.is_some() {
            self.message = Some(("Wait for the check to finish.".into(), theme::gold()));
            return;
        }
        if let Err(e) = saves.switch(slot, &self.progress, &self.stats) {
            self.message = Some((format!("Couldn't open save {slot}: {e:#}"), theme::bad()));
            return;
        }
        self.reload();
        self.resume();
        self.message = Some((format!("Save {slot} is open."), theme::good()));
    }

    fn delete_slot(&mut self, slot: usize, confirmed: bool) {
        let Some(saves) = &mut self.saves else {
            return;
        };
        if saves.slot(slot).is_none() {
            return;
        }
        if self.checking.is_some() {
            self.message = Some(("Wait for the check to finish.".into(), theme::gold()));
            return;
        }
        if !confirmed {
            self.confirm_delete = Some(slot);
            self.message = Some((
                format!("Press x again to delete save {slot}, solutions included."),
                theme::bad(),
            ));
            return;
        }
        let was_active = slot == saves.active;
        match saves.delete(slot, &self.progress, &self.stats) {
            Ok(aside) => {
                if was_active {
                    self.reload();
                }
                let row = self.title_row;
                self.show_title();
                self.title_row = row.min(self.title_entries.len() - 1);
                self.message = Some((
                    format!(
                        "Save {slot} is empty. The old one is in {}.",
                        aside.display()
                    ),
                    theme::info(),
                ));
            }
            Err(e) => {
                self.message = Some((format!("Couldn't delete save {slot}: {e:#}"), theme::bad()));
            }
        }
    }

    fn slot_line(&self, slot: usize) -> Vec<Span<'static>> {
        let active = self.saves.as_ref().is_some_and(|s| s.active == slot);
        let saved: Option<(Progress, Stats)> = if active {
            Some((self.progress.clone(), self.stats.clone()))
        } else {
            self.saves.as_ref().and_then(|s| s.slot(slot))
        };
        let dim = Style::new().fg(theme::dim());
        let Some((progress, stats)) = saved else {
            return vec![
                Span::raw(format!("Save {slot}  ")),
                Span::styled("empty: start from the beginning", dim),
            ];
        };
        let tasks = self
            .course
            .steps
            .iter()
            .filter(|s| !s.optional && matches!(s.kind, StepKind::Task(_)));
        let (mut total, mut solved) = (0, 0);
        for step in tasks {
            total += 1;
            solved += usize::from(progress.done.contains(&step.key()));
        }
        let mut spans = vec![Span::raw(format!("Save {slot}  "))];
        spans.extend(bar(10, solved, total, theme::good()));
        spans.push(Span::styled(
            format!(
                "  {solved}/{total} solved · {}",
                stats::format_seconds(stats.seconds())
            ),
            dim,
        ));
        if active {
            spans.push(Span::styled(
                "  ● open",
                Style::new().fg(theme::good()).bold(),
            ));
        }
        spans
    }

    pub(super) fn draw_title(&mut self, f: &mut Frame, area: Rect) {
        let ms = self.born.elapsed().as_millis();
        let still = theme::plain();
        let ms = if still { 1000 } else { ms };
        let menu_height = self.title_entries.len() as u16 + 2;
        let logo_width = LOGO[0].chars().count() as u16;
        let roomy = area.width >= logo_width + 4 && area.height >= menu_height + 14;
        let logo_only = !roomy && area.width >= logo_width + 4 && area.height >= menu_height + 6;

        let mut top: Vec<Line> = Vec::new();
        if roomy {
            for l in crab(ms, false) {
                top.push(Line::styled(l, Style::new().fg(theme::accent()).bold()));
            }
            top.push(Line::default());
        }
        if roomy || logo_only {
            // A band of light wanders over the letters.
            let light = (ms % 5200) as f32 / 5200.0 * (logo_width as f32 + 60.0) - 30.0;
            for l in LOGO {
                let spans = l.chars().enumerate().map(|(x, c)| {
                    let near = 1.0 - ((x as f32 - light).abs() / 9.0).min(1.0);
                    let color = if still {
                        theme::accent()
                    } else {
                        theme::blend(theme::accent(), Color::Rgb(255, 236, 205), near)
                    };
                    Span::styled(c.to_string(), Style::new().fg(color).bold())
                });
                top.push(Line::from(spans.collect::<Vec<_>>()));
            }
        } else {
            top.push(Line::styled(
                "Rust by Example",
                Style::new().fg(theme::accent()).bold(),
            ));
        }
        top.push(Line::default());
        top.push(self.tagline());
        top.push(Line::default());

        let height = top.len() as u16 + menu_height;
        let all = centered(area, 84, height);
        let head = Rect {
            height: (top.len() as u16).min(all.height),
            ..all
        };
        f.render_widget(Paragraph::new(top).alignment(Alignment::Center), head);
        let menu = Rect {
            y: all.y + head.height,
            height: all.height - head.height,
            ..all
        };

        let mut rows = Vec::new();
        for (r, entry) in self.title_entries.iter().enumerate() {
            let on = r == self.title_row;
            let key = |i: usize| self.course.steps[i].title().replace("Exercise: ", "");
            let dim = Style::new().fg(theme::dim());
            let mut spans = match *entry {
                Entry::Continue => vec![
                    Span::styled("Continue  ", Style::new().bold()),
                    Span::styled(key(self.idx), dim),
                ],
                Entry::Practise(i) => vec![
                    Span::raw("Practise again  "),
                    Span::styled(
                        format!("{}: tricky last time, see if it sticks", key(i)),
                        dim,
                    ),
                ],
                Entry::Slot(slot) => self.slot_line(slot),
                Entry::Sync => self.sync_line(),
                Entry::Stats => vec![Span::raw("Badges and stats")],
                Entry::Quit => vec![Span::raw("Quit")],
            };
            let mark = if on { " ▸ " } else { "   " };
            spans.insert(
                0,
                Span::styled(mark, Style::new().fg(theme::accent()).bold()),
            );
            if on {
                let used: usize = spans.iter().map(Span::width).sum();
                let rest = (menu.width as usize).saturating_sub(used + 2);
                spans.push(Span::raw(" ".repeat(rest)));
            }
            let line = Line::from(spans);
            rows.push(if on {
                line.style(Style::new().bg(theme::selected()))
            } else {
                line
            });
        }
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(theme::dim()));
        f.render_widget(Clear, menu);
        f.render_widget(Paragraph::new(rows).block(block), menu);
    }

    fn tagline(&self) -> Line<'static> {
        let dim = Style::new().fg(theme::dim());
        let updated = self.stats.updated.len();
        if updated > 0 {
            let pages = if updated == 1 { "page" } else { "pages" };
            return Line::from(vec![
                Span::styled(" NEW ", new_badge()),
                Span::styled(
                    format!(" in {updated} {pages} you've read. Find them in the contents (t)."),
                    dim,
                ),
            ]);
        }
        match self.stats.streak(stats::today()) {
            0 | 1 => Line::styled("read a page · try it · make it yours", dim),
            n => Line::styled(format!("{n} days in a row. Welcome back!"), dim),
        }
    }
}

pub fn new_badge() -> Style {
    Style::new().fg(Color::Black).bg(theme::gold()).bold()
}
