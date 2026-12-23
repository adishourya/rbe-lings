//! Rendering a Rust by Example page (CommonMark plus mdbook code-block flags) to terminal lines.

use crate::highlight::RustHighlighter;
use crate::theme;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

pub fn render(md: &str) -> Vec<Line<'static>> {
    let mut r = Renderer::default();
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    for event in Parser::new_ext(md, opts) {
        r.event(event);
    }
    r.finish()
}

/// A book page between the two halves of our note on it. A coloured rule marks each half, so it's
/// clear which words are the book's and which are the course's.
pub fn render_with_note(page: &str, before: &str, after: &str) -> Vec<Line<'static>> {
    let rule = |title: &str| {
        Line::from(Span::styled(
            format!("━━ {title} ━━"),
            Style::new().fg(theme::accent()).bold(),
        ))
    };
    let mut lines = Vec::new();
    for (title, md) in [
        ("Before you read: the idea", before),
        ("Rust by Example", page),
        ("When to use it, C, and why Rust does it this way", after),
    ] {
        if md.is_empty() {
            continue;
        }
        if !lines.is_empty() {
            lines.push(Line::default());
        }
        lines.push(rule(title));
        lines.push(Line::default());
        lines.extend(render(md));
    }
    lines
}

/// Highlighted, line-numbered Rust source (for exercise files).
pub fn source(code: &str) -> Vec<Line<'static>> {
    let mut hl = RustHighlighter::default();
    let gutter = Style::new().fg(theme::dim());
    code.lines()
        .enumerate()
        .map(|(i, l)| {
            let mut spans = vec![Span::styled(format!("{:>4} │ ", i + 1), gutter)];
            spans.extend(hl.line(l));
            Line::from(spans)
        })
        .collect()
}

fn dim() -> Style {
    Style::new().fg(theme::dim())
}

/// The text of a box is this wide at most: a page is 96 wide, less the bar.
const BOX_WIDTH: usize = 92;

/// Breaks a line between words.
fn wrap(spans: Vec<Span<'static>>, width: usize) -> Vec<Vec<Span<'static>>> {
    let mut lines = vec![Vec::new()];
    let mut used = 0;
    // A word may consist of several spans, like `code` followed by a full stop.
    let mut word: Vec<Span<'static>> = Vec::new();
    let mut place = |word: &mut Vec<Span<'static>>, used: &mut usize| {
        let len: usize = word.iter().map(Span::width).sum();
        let text: usize = word
            .iter()
            .map(|s| Span::raw(s.content.trim_end()).width())
            .sum();
        if *used > 0 && *used + text > width {
            lines.push(Vec::new());
            *used = 0;
        }
        *used += len;
        lines.last_mut().unwrap().append(word);
    };
    for span in spans {
        for piece in span.content.split_inclusive(' ') {
            word.push(Span::styled(piece.to_string(), span.style));
            if piece.ends_with(' ') {
                place(&mut word, &mut used);
            }
        }
    }
    place(&mut word, &mut used);
    lines
}

#[derive(Default)]
struct Renderer {
    lines: Vec<Line<'static>>,
    spans: Vec<Span<'static>>,
    styles: Vec<Style>,
    /// One entry per open list: `Some(next number)` for ordered lists.
    lists: Vec<Option<u64>>,
    pending_bullet: Option<String>,
    quote_depth: usize,
    /// A box (`> **Curious?** ...`) has its own colour, by its first words.
    quote_color: Option<Color>,
    /// `Some((lang, buffer))` while inside a code block.
    code: Option<(String, String)>,
    links: Vec<String>,
    open_links: Vec<String>,
    /// The rows of the table being read, each a list of cells.
    table: Vec<Vec<Line<'static>>>,
}

impl Renderer {
    fn style(&self) -> Style {
        self.styles
            .iter()
            .fold(Style::default(), |acc, s| acc.patch(*s))
    }

    fn prefix(&mut self) -> Vec<Span<'static>> {
        let mut prefix = Vec::new();
        if self.quote_depth > 0 {
            prefix.push(Span::styled(
                "▎ ".repeat(self.quote_depth),
                Style::new().fg(self.quote_color.unwrap_or(theme::cool())),
            ));
        }
        if let Some(bullet) = self.pending_bullet.take() {
            prefix.push(Span::styled(bullet, Style::new().fg(theme::gold())));
        } else if !self.lists.is_empty() {
            prefix.push(Span::raw("  ".repeat(self.lists.len())));
        }
        prefix
    }

    fn flush(&mut self) {
        if self.spans.is_empty() && self.pending_bullet.is_none() {
            return;
        }
        if self.quote_depth > 0 {
            // Wrapped here, so that every line of a box gets its bar.
            for spans in wrap(std::mem::take(&mut self.spans), BOX_WIDTH) {
                let mut line = self.prefix();
                line.extend(spans);
                self.lines.push(Line::from(line));
            }
            return;
        }
        let mut spans = self.prefix();
        spans.append(&mut self.spans);
        self.lines.push(Line::from(spans));
    }

    fn blank(&mut self) {
        if self.lines.last().is_some_and(|l| l.width() > 0) {
            self.lines.push(Line::default());
        }
    }

    fn text(&mut self, text: &str) {
        if self.quote_depth > 0 && self.spans.is_empty() && self.quote_color.is_none() {
            self.quote_color = match text {
                "Curious?" => Some(theme::gold()),
                "Footgun" => Some(theme::bad()),
                "In C" | "In Python" => Some(theme::info()),
                _ => None,
            };
            if let Some(color) = self.quote_color {
                let style = Style::new().fg(color).bold();
                self.spans.push(Span::styled(text.to_string(), style));
                return;
            }
        }
        let style = self.style();
        self.spans.push(Span::styled(text.to_string(), style));
    }

    fn code_block(&mut self, lang: &str, code: &str) {
        let flags: Vec<&str> = lang
            .split(',')
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .collect();
        let is_rust = flags.first().is_none_or(|f| *f == "rust");
        let is_c = flags.first() == Some(&"c");
        let mut label = flags.first().copied().unwrap_or("code").to_string();
        if is_c {
            label = "C".into();
        }
        if flags.contains(&"compile_fail") {
            label.push_str(" · does not compile (on purpose)");
        } else if flags.contains(&"should_panic") {
            label.push_str(" · panics (on purpose)");
        } else if flags.contains(&"wrong") {
            label.push_str(" · compiles, but it's wrong");
        }
        let frame = if flags.contains(&"wrong") {
            Style::new().fg(theme::bad())
        } else {
            dim()
        };
        self.lines
            .push(Line::from(Span::styled(format!("╭─ {label}"), frame)));
        let mut hl = RustHighlighter::for_language(is_c);
        for line in code.lines() {
            // mdbook hides Rust lines starting with `# ` (boilerplate around an example).
            let trimmed = line.trim_start();
            if (is_rust || is_c) && (trimmed == "#" || trimmed.starts_with("# ")) {
                continue;
            }
            let mut spans = vec![Span::styled("│ ", frame)];
            if is_rust || is_c {
                spans.extend(hl.line(line));
            } else {
                spans.push(Span::styled(line.to_string(), Style::new().fg(Color::Gray)));
            }
            self.lines.push(Line::from(spans));
        }
        self.lines.push(Line::from(Span::styled("╰─", frame)));
        self.lines.push(Line::default());
    }

    /// Writes out the finished table with its columns lined up, and a rule under the heading row.
    fn table(&mut self) {
        let rows = std::mem::take(&mut self.table);
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        let widths: Vec<usize> = (0..columns)
            .map(|c| {
                let cells = rows.iter().filter_map(|r| r.get(c));
                cells.map(Line::width).max().unwrap_or(0)
            })
            .collect();
        for (i, row) in rows.into_iter().enumerate() {
            let mut spans = Vec::new();
            for (c, (cell, width)) in row.into_iter().zip(&widths).enumerate() {
                if c > 0 {
                    spans.push(Span::styled(" │ ", dim()));
                }
                let pad = width - cell.width();
                spans.extend(cell.spans.into_iter().map(|s| match i {
                    0 => s.patch_style(Style::new().add_modifier(Modifier::BOLD)),
                    _ => s,
                }));
                if c + 1 < columns {
                    spans.push(Span::raw(" ".repeat(pad)));
                }
            }
            self.lines.push(Line::from(spans));
            if i == 0 {
                let rule: Vec<String> = widths.iter().map(|w| "─".repeat(*w)).collect();
                self.lines
                    .push(Line::from(Span::styled(rule.join("─┼─"), dim())));
            }
        }
    }

    fn event(&mut self, event: Event) {
        if let Some((_, buf)) = &mut self.code {
            match event {
                Event::Text(t) => buf.push_str(&t),
                Event::End(TagEnd::CodeBlock) => {
                    let (lang, buf) = self.code.take().unwrap_or_default();
                    self.code_block(&lang, &buf);
                }
                _ => {}
            }
            return;
        }
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(t) => self.text(&t),
            Event::Code(t) => {
                let style = self.style().patch(Style::new().fg(theme::gold()));
                self.spans.push(Span::styled(t.to_string(), style));
            }
            Event::SoftBreak => self.text(" "),
            Event::HardBreak => self.flush(),
            Event::Rule => {
                self.flush();
                self.lines
                    .push(Line::from(Span::styled("─".repeat(40), dim())));
                self.blank();
            }
            Event::Html(t) | Event::InlineHtml(t) => {
                self.spans
                    .push(Span::styled(t.trim_end().to_string(), dim()));
            }
            Event::FootnoteReference(t) => self.text(&format!("[^{t}]")),
            Event::TaskListMarker(done) => self.text(if done { "[x] " } else { "[ ] " }),
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Heading { level, .. } => {
                self.flush();
                self.blank();
                let style = match level {
                    HeadingLevel::H1 => Style::new()
                        .fg(theme::accent())
                        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                    HeadingLevel::H2 => Style::new().fg(theme::info()).add_modifier(Modifier::BOLD),
                    _ => Style::new().fg(theme::cool()).add_modifier(Modifier::BOLD),
                };
                self.styles.push(style);
            }
            Tag::BlockQuote(_) => {
                self.flush();
                self.quote_depth += 1;
            }
            Tag::CodeBlock(kind) => {
                self.flush();
                self.blank();
                let lang = match kind {
                    CodeBlockKind::Fenced(lang) => lang.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((lang, String::new()));
            }
            Tag::List(start) => {
                self.flush();
                self.lists.push(start);
            }
            Tag::Item => {
                self.flush();
                let depth = self.lists.len().max(1);
                let marker = match self.lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        format!("{}. ", *n - 1)
                    }
                    _ => "• ".to_string(),
                };
                self.pending_bullet = Some(format!("{}{marker}", "  ".repeat(depth - 1)));
            }
            Tag::Emphasis => self
                .styles
                .push(Style::new().add_modifier(Modifier::ITALIC)),
            Tag::Strong => self.styles.push(Style::new().add_modifier(Modifier::BOLD)),
            Tag::Strikethrough => self
                .styles
                .push(Style::new().add_modifier(Modifier::CROSSED_OUT)),
            Tag::Link { dest_url, .. } => {
                self.styles.push(
                    Style::new()
                        .fg(theme::cool())
                        .add_modifier(Modifier::UNDERLINED),
                );
                self.open_links.push(dest_url.to_string());
            }
            Tag::Image { dest_url, .. } => {
                self.text("[image: ");
                self.open_links.push(dest_url.to_string());
            }
            Tag::TableHead | Tag::TableRow => self.table.push(Vec::new()),
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph => {
                self.flush();
                if self.lists.is_empty() {
                    self.blank();
                }
            }
            TagEnd::Heading(_) => {
                self.styles.pop();
                self.flush();
                self.blank();
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.quote_depth = self.quote_depth.saturating_sub(1);
                if self.quote_depth == 0 {
                    self.quote_color = None;
                    self.blank();
                }
            }
            TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
                if self.lists.is_empty() {
                    self.blank();
                }
            }
            TagEnd::Item => self.flush(),
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => {
                self.styles.pop();
            }
            TagEnd::Link | TagEnd::Image => {
                if tag == TagEnd::Link {
                    self.styles.pop();
                } else {
                    self.text("]");
                }
                let dest = self.open_links.pop().unwrap_or_default();
                let n = match self.links.iter().position(|l| *l == dest) {
                    Some(i) => i + 1,
                    None => {
                        self.links.push(dest);
                        self.links.len()
                    }
                };
                self.spans.push(Span::styled(format!("[{n}]"), dim()));
            }
            TagEnd::TableCell => {
                let cell = Line::from(std::mem::take(&mut self.spans));
                if let Some(row) = self.table.last_mut() {
                    row.push(cell);
                }
            }
            TagEnd::Table => {
                self.table();
                self.blank();
            }
            _ => {}
        }
    }

    fn finish(mut self) -> Vec<Line<'static>> {
        self.flush();
        if !self.links.is_empty() {
            self.blank();
            self.lines.push(Line::from(Span::styled(
                "Links",
                dim().add_modifier(Modifier::BOLD),
            )));
            for (i, link) in self.links.iter().enumerate() {
                self.lines.push(Line::from(Span::styled(
                    format!("[{}] {link}", i + 1),
                    dim(),
                )));
            }
        }
        while self.lines.last().is_some_and(|l| l.width() == 0) {
            self.lines.pop();
        }
        self.lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_programs_are_marked_and_hide_their_includes() {
        let shown: Vec<String> = render("```c,wrong,quiet\nint x;\n# #include <stdio.h>\n```\n")
            .iter()
            .map(|l| l.to_string())
            .collect();
        assert_eq!(shown[0], "╭─ C · compiles, but it's wrong");
        assert_eq!(shown[1], "│ int x;");
        assert_eq!(shown[2], "╰─");
    }

    #[test]
    fn every_line_of_a_box_has_its_bar() {
        let md = format!(
            "> **Curious?** {}`code`, and more.\n",
            "some words ".repeat(20)
        );
        let lines = render(&md);
        assert!(lines.len() > 1);
        for line in &lines {
            assert!(line.to_string().starts_with("▎ "), "{line}");
            assert!(line.width() <= BOX_WIDTH + 2, "{line}");
        }
    }
}
