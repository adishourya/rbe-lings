//! A small, line-based Rust syntax highlighter: good enough for book examples and exercises.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "union",
    "unsafe", "use", "where", "while", "yield",
];

fn style(color: Color) -> Style {
    Style::new().fg(color)
}

#[derive(Default)]
pub struct RustHighlighter {
    in_block_comment: bool,
}

impl RustHighlighter {
    pub fn line(&mut self, src: &str) -> Vec<Span<'static>> {
        let comment = style(Color::DarkGray).add_modifier(Modifier::ITALIC);
        let chars: Vec<char> = src.chars().collect();
        let n = chars.len();
        let mut spans = Vec::new();
        let mut plain = String::new();
        let take = |from: usize, to: usize| chars[from..to].iter().collect::<String>();
        let push = |spans: &mut Vec<Span<'static>>, plain: &mut String, s: String, st: Style| {
            if !plain.is_empty() {
                spans.push(Span::raw(std::mem::take(plain)));
            }
            spans.push(Span::styled(s, st));
        };

        let mut i = 0;
        while i < n {
            if self.in_block_comment {
                let end =
                    (i..n.saturating_sub(1)).find(|&j| chars[j] == '*' && chars[j + 1] == '/');
                let to = match end {
                    Some(j) => {
                        self.in_block_comment = false;
                        j + 2
                    }
                    None => n,
                };
                push(&mut spans, &mut plain, take(i, to), comment);
                i = to;
                continue;
            }
            let c = chars[i];
            let next = chars.get(i + 1).copied();
            if c == '/' && next == Some('/') {
                push(&mut spans, &mut plain, take(i, n), comment);
                break;
            }
            if c == '/' && next == Some('*') {
                self.in_block_comment = true;
                continue;
            }
            if c == '"' {
                let mut j = i + 1;
                while j < n && chars[j] != '"' {
                    j += if chars[j] == '\\' { 2 } else { 1 };
                }
                let to = (j + 1).min(n);
                push(&mut spans, &mut plain, take(i, to), style(Color::Green));
                i = to;
                continue;
            }
            if c == '\'' {
                // A char literal ('a', '\n', '\u{1F600}') or a lifetime ('a).
                let close = if next == Some('\\') {
                    (i + 2..n.min(i + 12)).find(|&j| chars[j] == '\'')
                } else if chars.get(i + 2) == Some(&'\'') {
                    Some(i + 2)
                } else {
                    None
                };
                if let Some(j) = close {
                    push(&mut spans, &mut plain, take(i, j + 1), style(Color::Green));
                    i = j + 1;
                } else {
                    let mut j = i + 1;
                    while j < n && (chars[j].is_alphanumeric() || chars[j] == '_') {
                        j += 1;
                    }
                    push(
                        &mut spans,
                        &mut plain,
                        take(i, j),
                        style(Color::LightMagenta),
                    );
                    i = j;
                }
                continue;
            }
            if c == '#' && matches!(next, Some('[') | Some('!')) {
                let to = (i..n).find(|&j| chars[j] == ']').map_or(n, |j| j + 1);
                push(&mut spans, &mut plain, take(i, to), style(Color::LightBlue));
                i = to;
                continue;
            }
            if c.is_ascii_digit() {
                let mut j = i;
                while j < n && (chars[j].is_alphanumeric() || chars[j] == '_' || chars[j] == '.') {
                    // Stop before `..` in ranges like `0..10`.
                    if chars[j] == '.' && chars.get(j + 1) == Some(&'.') {
                        break;
                    }
                    j += 1;
                }
                push(&mut spans, &mut plain, take(i, j), style(Color::LightRed));
                i = j;
                continue;
            }
            if c.is_alphabetic() || c == '_' {
                let mut j = i;
                while j < n && (chars[j].is_alphanumeric() || chars[j] == '_') {
                    j += 1;
                }
                let word = take(i, j);
                if chars.get(j) == Some(&'!') {
                    push(
                        &mut spans,
                        &mut plain,
                        take(i, j + 1),
                        style(Color::LightCyan),
                    );
                    i = j + 1;
                    continue;
                }
                let st = if KEYWORDS.contains(&word.as_str()) {
                    Some(style(Color::Magenta).add_modifier(Modifier::BOLD))
                } else if word.starts_with(|c: char| c.is_uppercase()) {
                    Some(style(Color::Yellow))
                } else if chars.get(j) == Some(&'(') {
                    Some(style(Color::Blue))
                } else {
                    None
                };
                match st {
                    Some(st) => push(&mut spans, &mut plain, word, st),
                    None => plain.push_str(&word),
                }
                i = j;
                continue;
            }
            plain.push(c);
            i += 1;
        }
        if !plain.is_empty() {
            spans.push(Span::raw(plain));
        }
        spans
    }
}
