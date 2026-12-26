//! The question before leaving: what's close, a friendly word, and one key to go or to stay.

use super::App;
use super::profile::chapter_number;
use super::widgets::{centered, crab};
use crate::course::format_minutes;
use crate::stats;
use crate::theme;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};
use std::time::Instant;

/// This many minutes or fewer count as close.
const SO_CLOSE: u32 = 25;

const GOODBYES: [&str; 8] = [
    "The crab has put the kettle on. That's 350 cents.",
    "Leaving so soon? The compiler just started to like you.",
    "You only borrow the terminal. Time to give it back?",
    "Nothing leaks when you leave. Rust cleans up.",
    "A break is part of learning. Your brain compiles in the background.",
    "The semicolons will wait for you;",
    "0 errors, 1 warning: unused evening.",
    "Clippy suggests: stretch your legs.",
];

/// The question is open.
pub struct Leaving {
    since: Instant,
    /// Which goodbye to say.
    pick: usize,
}

impl Leaving {
    pub fn new() -> Leaving {
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        Leaving {
            since: Instant::now(),
            pick: time as usize % GOODBYES.len(),
        }
    }
}

/// Something within reach: how long it takes, and what it is.
#[derive(Debug, PartialEq)]
pub(super) struct Goal {
    pub minutes: u32,
    pub what: String,
}

impl App {
    /// The next exercise, the end of the chapter and the next rank, nearest first.
    pub(super) fn goals(&self) -> Vec<Goal> {
        let Some(gate) = self.gate() else {
            return Vec::new();
        };
        let steps = &self.course.steps;
        let counted = |i: &usize| !steps[*i].optional;
        let until = |end: usize| self.minutes_left((0..end).filter(counted));
        let chapter = steps[gate].chapter;
        let number = chapter_number(&self.course.chapters[chapter]);
        let mut goals = vec![Goal {
            minutes: until(gate + 1),
            what: format!(
                "until you've solved {}",
                steps[gate].title().replace("Exercise: ", "")
            ),
        }];

        let chapter_end = 1 + self.chapter_steps(chapter).last().unwrap_or(gate);
        let rank_at = (gate..steps.len()).filter(counted).find_map(|i| {
            let n = chapter_number(&self.course.chapters[steps[i].chapter]);
            let rank = stats::rank(Some(n));
            (rank != self.rank()).then_some((i, rank))
        });
        let mut chapter_goal = format!("until chapter {number} is closed");
        match rank_at {
            Some((i, rank)) if i == chapter_end => {
                chapter_goal.push_str(&format!(", and you're a {rank}"));
                goals.push(Goal {
                    minutes: until(chapter_end),
                    what: chapter_goal,
                });
            }
            _ => {
                goals.push(Goal {
                    minutes: until(chapter_end),
                    what: chapter_goal,
                });
                let (end, rank) = rank_at.unwrap_or((steps.len(), stats::rank(None)));
                goals.push(Goal {
                    minutes: until(end),
                    what: format!("until you're a {rank}"),
                });
            }
        }
        // The last exercise of a chapter closes it, too: once is enough.
        goals.dedup_by(|later, earlier| {
            later.minutes == earlier.minutes && later.what.contains("closed") && {
                earlier.what = later.what.clone();
                true
            }
        });
        goals
    }

    fn leaving_text(&self, pick: usize) -> Vec<Line<'static>> {
        let dim = Style::new().fg(theme::dim());
        let gold = Style::new().fg(theme::gold()).bold();
        let goals = self.goals();
        let close = goals
            .iter()
            .any(|g| g.what.contains("closed") && g.minutes <= SO_CLOSE);
        let mut lines = vec![
            Line::styled(
                if close {
                    "So close! Leave now?"
                } else {
                    "Leaving already?"
                },
                Style::new().bold(),
            ),
            Line::styled(GOODBYES[pick % GOODBYES.len()], dim),
            Line::default(),
        ];
        if goals.is_empty() {
            lines.push(Line::styled(
                "You've finished the whole course. Take a bow.",
                gold,
            ));
        }
        for g in goals {
            let only = if g.minutes <= SO_CLOSE { "only " } else { "" };
            lines.push(Line::from(vec![
                Span::styled(format!("{only}{} ", format_minutes(g.minutes)), gold),
                Span::raw(g.what),
            ]));
        }
        let today = stats::today();
        let solved = self
            .stats
            .tasks
            .values()
            .filter(|t| t.last_day == Some(today))
            .count();
        if solved > 0 {
            let s = if solved == 1 { "" } else { "s" };
            lines.push(Line::default());
            lines.push(Line::styled(
                format!("Solved today: {solved} exercise{s}. Well done."),
                Style::new().fg(theme::good()),
            ));
        }
        if let Some(warning) = self.unsent_warning() {
            lines.push(Line::default());
            lines.push(Line::styled(warning, gold));
        }
        lines
    }

    pub(super) fn draw_leaving(&self, f: &mut Frame, area: Rect) {
        let Some(leaving) = &self.leaving else {
            return;
        };
        let ms = if theme::plain() {
            1000
        } else {
            leaving.since.elapsed().as_millis()
        };
        let text = self.leaving_text(leaving.pick);
        // The answer comes last, so it must fit: without the crab if there's little room.
        let mut lines = Vec::new();
        if area.height as usize >= text.len() + 9 {
            let style = Style::new().fg(theme::accent()).bold();
            lines.extend(crab(ms, false).map(|l| Line::styled(l, style)));
            lines.push(Line::default());
        }
        let key = Style::new().fg(theme::info()).bold();
        lines.extend(text);
        lines.push(Line::default());
        lines.push(Line::from(vec![
            Span::styled("q", key),
            Span::raw(" leave     "),
            Span::styled("any other key", key),
            Span::raw(" stay"),
        ]));
        let place = centered(area, 74, lines.len() as u16 + 2);
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(theme::accent()))
            .title_bottom(Line::styled(
                if self.unsent_warning().is_some() {
                    " saved on this computer "
                } else {
                    " everything is saved "
                },
                Style::new().fg(theme::dim()),
            ));
        f.render_widget(Clear, place);
        f.render_widget(
            Paragraph::new(lines)
                .alignment(Alignment::Center)
                .block(block),
            place,
        );
    }
}
