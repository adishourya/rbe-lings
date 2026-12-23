//! Badges and stats of the open save.

use super::App;
use super::widgets::{bar, centered};
use crate::course::StepKind;
use crate::stats::{self, BADGES, format_seconds};
use crate::theme;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};

/// The number at the start of a chapter's title.
pub(super) fn chapter_number(title: &str) -> u32 {
    title
        .split(' ')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

impl App {
    pub(super) fn xp(&self) -> u32 {
        self.course
            .steps
            .iter()
            .enumerate()
            .filter(|(i, _)| self.is_done(*i))
            .filter_map(|(_, step)| match &step.kind {
                StepKind::Task(t) => {
                    Some(stats::xp(self.stats.stars(&step.key()), t.is_milestone()))
                }
                StepKind::Read { .. } => None,
            })
            .sum()
    }

    pub(super) fn rank(&self) -> &'static str {
        let title = self
            .gate()
            .map(|g| &self.course.chapters[self.course.steps[g].chapter]);
        stats::rank(title.map(|t| chapter_number(t)))
    }

    pub(super) fn draw_stats(&mut self, f: &mut Frame, area: Rect) {
        let dim = Style::new().fg(theme::dim());
        let bold = Style::new().bold();
        let gold = Style::new().fg(theme::gold()).bold();
        let head = Style::new().fg(theme::accent()).bold();
        let tasks: Vec<usize> = (0..self.course.steps.len())
            .filter(|&i| matches!(self.course.steps[i].kind, StepKind::Task(_)))
            .filter(|&i| !self.course.steps[i].optional)
            .collect();
        let solved: Vec<usize> = tasks.iter().copied().filter(|&i| self.is_done(i)).collect();
        let today = stats::today();

        let mut lines = vec![Line::from(vec![
            Span::styled(self.rank(), gold),
            Span::styled(format!("  ·  {} XP", self.xp()), bold),
        ])];
        lines.push(Line::default());
        let mut line = vec![Span::styled("Solved     ", dim)];
        line.extend(bar(24, solved.len(), tasks.len(), theme::good()));
        line.push(Span::raw(format!("  {}/{}", solved.len(), tasks.len())));
        lines.push(Line::from(line));
        lines.push(Line::from(vec![
            Span::styled("Time       ", dim),
            Span::raw(format_seconds(self.stats.seconds())),
        ]));
        let days = self.stats.days.len();
        lines.push(Line::from(vec![
            Span::styled("Practice   ", dim),
            Span::raw(match (days, self.stats.streak(today)) {
                (0, _) => "starts with your next solved exercise".to_string(),
                (1, _) => "1 day so far".to_string(),
                (_, 0 | 1) => format!("{days} days so far"),
                (_, n) => format!("{days} days so far, the last {n} in a row"),
            }),
        ]));
        let old = solved
            .iter()
            .filter(|&&i| self.stats.stars(&self.course.steps[i].key()).is_none())
            .count();
        if old > 0 {
            lines.push(Line::styled(
                format!("           {old} solved before times and tries were kept"),
                dim,
            ));
        }

        lines.push(Line::default());
        lines.push(Line::styled("Badges", head));
        for b in &BADGES {
            let n = self.stats.badges.get(b.id).copied().unwrap_or(0);
            let (icon, name) = if n > 0 { (gold, bold) } else { (dim, dim) };
            let times = if n > 0 {
                format!("×{n}")
            } else {
                String::new()
            };
            lines.push(Line::from(vec![
                Span::styled(format!(" {}  ", b.icon), icon),
                Span::styled(format!("{:<17}", b.name), name),
                Span::styled(format!("{times:<5}"), gold),
                Span::styled(b.what, dim),
            ]));
        }

        let mut hard: Vec<(u32, String)> = solved
            .iter()
            .filter_map(|&i| {
                let last = self
                    .stats
                    .task(&self.course.steps[i].key())?
                    .last
                    .as_ref()?;
                let title = self.course.steps[i].title().replace("Exercise: ", "");
                (last.fails > 0).then_some((last.fails, title))
            })
            .collect();
        hard.sort_by(|a, b| b.cmp(a));
        if !hard.is_empty() {
            lines.push(Line::default());
            lines.push(Line::styled("Took the most tries", head));
            for (fails, title) in hard.iter().take(3) {
                lines.push(Line::from(vec![
                    Span::raw(format!(" {title:<34} ")),
                    Span::styled(format!("{} submits", fails + 1), dim),
                ]));
            }
        }

        let area = centered(area, 84, lines.len() as u16 + 4);
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(theme::dim()))
            .title(Span::styled(" Badges and stats ", bold))
            .padding(Padding::symmetric(2, 1));
        let inner = block.inner(area);
        f.render_widget(block, area);
        let para = self.stats_scroll.apply(Paragraph::new(lines), inner);
        f.render_widget(para, inner);
        self.stats_scroll.scrollbar(f, area);
    }
}
