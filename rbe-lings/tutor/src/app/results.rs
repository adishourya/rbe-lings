//! What you see when an exercise or milestone passes.

use super::App;
use super::widgets::{CONFETTI_MS, centered, confetti, crab};
use crate::course::StepKind;
use crate::stats::{self, BADGES, Cleared, format_seconds};
use crate::theme;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Padding, Paragraph};
use std::time::Instant;

pub struct Results {
    pub since: Instant,
    pub name: String,
    pub cleared: Cleared,
    pub xp: u32,
    /// The new rank, if this pass brought one.
    pub rank: Option<&'static str>,
    /// The chapter this pass finished.
    pub chapter: Option<String>,
}

/// When each part appears, in ms: the three stars, the numbers, the badges.
const STAR_MS: u128 = 380;
const NUMBERS_MS: u128 = 3 * STAR_MS + 150;
const COUNT_MS: u128 = 700;
const BADGES_MS: u128 = NUMBERS_MS + COUNT_MS;

impl Results {
    pub fn animating(&self) -> bool {
        !theme::plain() && self.since.elapsed().as_millis() < CONFETTI_MS.max(BADGES_MS + 200)
    }
}

impl App {
    /// Records a pass of the current step and prepares its results.
    pub(super) fn passed(&mut self, clippy_clean: bool) {
        let i = self.idx;
        let key = self.course.steps[i].key();
        let (xp, rank) = (self.xp(), self.rank());
        let chapter = self.course.steps[i].chapter;
        let chapter_was_done = self.chapter_solved(chapter);
        self.progress.done.insert(key.clone());

        let StepKind::Task(task) = &self.course.steps[i].kind else {
            return;
        };
        let (name, milestone) = (task.title.clone(), task.is_milestone());
        if let Some(saves) = &self.saves
            && let Err(e) = saves.keep_solved(&task.files)
        {
            self.message = Some((format!("Couldn't save: {e:#}"), theme::bad()));
        }
        let cleared = self.stats.clear(&key, stats::today(), clippy_clean);
        let Some(mut cleared) = cleared else {
            self.message = Some((
                "✓ Still passes. To do it again from scratch, reset it with r r.".into(),
                theme::good(),
            ));
            return;
        };
        let mut chapter_done = None;
        if !chapter_was_done && self.chapter_solved(chapter) {
            cleared.badges.push("chapter");
            chapter_done = Some(self.course.chapters[chapter].clone());
            self.stats.earn("chapter");
        }
        if milestone && cleared.previous_best.is_none() {
            cleared.badges.push("milestone");
            self.stats.earn("milestone");
        }
        self.message = Some(("✓ Passed! Press n to continue.".into(), theme::good()));
        self.results = Some(Results {
            since: Instant::now(),
            name,
            cleared,
            xp: self.xp().saturating_sub(xp),
            rank: Some(self.rank()).filter(|r| *r != rank),
            chapter: chapter_done,
        });
    }

    fn chapter_solved(&self, chapter: usize) -> bool {
        self.chapter_steps(chapter)
            .all(|i| matches!(self.course.steps[i].kind, StepKind::Read { .. }) || self.is_done(i))
    }

    pub(super) fn draw_results(&self, f: &mut Frame, area: Rect) {
        let Some(r) = &self.results else { return };
        let ms = if theme::plain() {
            u128::MAX / 2
        } else {
            r.since.elapsed().as_millis()
        };
        let dim = Style::new().fg(theme::dim());
        let gold = Style::new().fg(theme::gold()).bold();
        let a = &r.cleared.attempt;
        let roomy = area.height >= 26;

        // Numbers run up to their value.
        let t = (ms.saturating_sub(NUMBERS_MS) as f64 / COUNT_MS as f64).min(1.0);
        let count = |n: u32| (n as f64 * (1.0 - (1.0 - t).powi(3))).round() as u32;
        let row = |label: &str, value: String, note: String| {
            Line::from(vec![
                Span::styled(format!("{label:>16}   "), dim),
                Span::styled(format!("{value:<14}"), Style::new().bold()),
                Span::styled(note, dim),
            ])
        };

        let mut lines = Vec::new();
        if roomy {
            for l in crab(ms % 1_000_000, true) {
                lines.push(Line::styled(l, Style::new().fg(theme::accent()).bold()).centered());
            }
            lines.push(Line::default());
        }
        let shown = (ms / STAR_MS).min(3) as u32;
        let mut stars = Vec::new();
        for i in 0..3 {
            if i > 0 {
                stars.push(Span::raw("   "));
            }
            stars.push(if i < a.stars().min(shown) {
                Span::styled("★", gold)
            } else {
                Span::styled("☆", dim)
            });
        }
        lines.push(Line::from(stars).centered());
        lines.push(Line::default());
        let head = match &r.chapter {
            Some(c) => format!("{c}: every exercise solved!"),
            None => format!("{} solved!", r.name),
        };
        lines.push(Line::styled(head, Style::new().fg(theme::good()).bold()).centered());
        lines.push(Line::default());

        let best = match &r.cleared.previous_best {
            Some(b) if r.cleared.is_best => format!("new best, was {}", format_seconds(b.seconds)),
            Some(b) => format!("best {}", format_seconds(b.seconds)),
            None => String::new(),
        };
        lines.push(row("time", format_seconds(count(a.seconds)), best));
        let fails = match a.fails {
            0 => "right the first time",
            1..=2 => "",
            _ => "and you kept at it",
        };
        lines.push(row(
            "failed submits",
            count(a.fails).to_string(),
            fails.into(),
        ));
        let help = match (a.hint, a.peeked) {
            (_, true) => "the solution",
            (true, _) => "the hint",
            _ => "none",
        };
        lines.push(row("help used", help.into(), String::new()));
        lines.push(row(
            "XP",
            format!("+{}", count(r.xp)),
            format!("{} in all · {}", self.xp(), self.rank()),
        ));
        if let Some((text, colour)) = self.upload_note() {
            lines.push(Line::from(vec![
                Span::styled(format!("{:>16}   ", "save"), dim),
                Span::styled(text, Style::new().fg(colour)),
            ]));
        }

        lines.push(Line::default());
        if let Some(rank) = r.rank {
            lines.push(Line::styled(format!("New rank: {rank}"), gold).centered());
        }
        for (i, badge) in BADGES
            .iter()
            .filter(|b| r.cleared.badges.contains(&b.id))
            .enumerate()
        {
            let visible = ms >= BADGES_MS + i as u128 * 180;
            lines.push(if visible {
                Line::from(vec![
                    Span::styled(format!("{} {}", badge.icon, badge.name), gold),
                    Span::styled(format!("  {}", badge.what), dim),
                ])
                .centered()
            } else {
                Line::default()
            });
        }
        lines.push(Line::default());
        lines.push(
            Line::from(vec![
                Span::styled("n", Style::new().fg(theme::info()).bold()),
                Span::styled(" continue    ", dim),
                Span::styled("esc", Style::new().fg(theme::info()).bold()),
                Span::styled(" back to the code", dim),
            ])
            .centered(),
        );

        if !theme::plain() {
            confetti(f.buffer_mut(), area, ms);
        }
        let popup = centered(area, 68, lines.len() as u16 + 4);
        let padding = if popup.height < lines.len() as u16 + 4 {
            Padding::horizontal(1)
        } else {
            Padding::symmetric(1, 1)
        };
        let block = Block::bordered()
            .border_type(BorderType::Double)
            .border_style(Style::new().fg(theme::gold()))
            .title(Line::styled(" Solved ", gold))
            .title_alignment(Alignment::Center)
            .padding(padding);
        f.render_widget(Clear, popup);
        f.render_widget(Paragraph::new(lines).block(block), popup);
    }
}
