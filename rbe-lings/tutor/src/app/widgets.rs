//! Small pieces shared by the screens: bars, stars, the confetti and the crab.

use crate::theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Span;

/// A progress bar `width` cells wide, exact to an eighth of a cell.
pub fn bar(width: usize, done: usize, total: usize, color: Color) -> Vec<Span<'static>> {
    const PART: [&str; 8] = ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];
    let mut eighths = (width * 8 * done.min(total))
        .checked_div(total)
        .unwrap_or(0);
    if done > 0 {
        eighths = eighths.max(1); // a start is a start
    }
    let part = PART[eighths % 8];
    let used = eighths / 8 + usize::from(!part.is_empty());
    vec![
        Span::styled(
            format!("{}{part}", "█".repeat(eighths / 8)),
            Style::new().fg(color),
        ),
        Span::styled("░".repeat(width - used), Style::new().fg(theme::dim())),
    ]
}

/// "★★☆". Steps solved before stats were kept get a plain "✓".
pub fn stars(stars: Option<u32>) -> Span<'static> {
    match stars {
        Some(n) => Span::styled(
            (0..3)
                .map(|i| if i < n { '★' } else { '☆' })
                .collect::<String>(),
            Style::new().fg(theme::gold()),
        ),
        None => Span::styled("✓  ", Style::new().fg(theme::good())),
    }
}

/// A crab with its claws up or down. It blinks now and then.
pub fn crab(ms: u128, happy: bool) -> [String; 4] {
    let beat = (ms / 350).is_multiple_of(2);
    let eyes = if happy {
        "^  ^"
    } else if ms % 4200 < 180 {
        "-  -"
    } else {
        "o  o"
    };
    if beat {
        [
            r"      _~^~^~_      ".into(),
            format!(r"  \) /  {eyes}  \ (/  "),
            r"    '_   --   _'    ".into(),
            r"    / '-----' \    ".into(),
        ]
    } else {
        [
            r"  _   _~^~^~_   _  ".into(),
            format!(r"  (\ /  {eyes}  \ /)  "),
            r"    '_   --   _'    ".into(),
            r"    \ '-----' /    ".into(),
        ]
    }
}

/// How long the confetti falls.
pub const CONFETTI_MS: u128 = 3200;

/// Draws confetti over `area`, `ms` after it was thrown. Each piece follows from its number and the
/// time alone, so there's nothing to keep track of.
pub fn confetti(buf: &mut Buffer, area: Rect, ms: u128) {
    if ms >= CONFETTI_MS || area.is_empty() {
        return;
    }
    let t = ms as f32 / 1000.0;
    let colors = [
        theme::accent(),
        theme::gold(),
        theme::good(),
        theme::info(),
        theme::bad(),
    ];
    let pieces = (area.width as usize).min(160);
    for i in 0..pieces {
        let random = |salt: usize| {
            let mut x = (i * 7 + salt * 131 + 17) as u32;
            x = (x ^ (x >> 7)).wrapping_mul(0x045d_9f3b);
            x = (x ^ (x >> 13)).wrapping_mul(0x045d_9f3b);
            ((x ^ (x >> 16)) % 1000) as f32 / 1000.0
        };
        // Thrown up from the bottom corners, then gravity.
        let left = i % 2 == 0;
        let (w, h) = (area.width as f32, area.height as f32);
        let speed = (0.1 + 0.65 * random(1)) * w / 1.6;
        let x = if left { speed * t } else { w - speed * t };
        let up = h * (0.9 + 0.75 * random(2));
        let y = h - up * t + h * 0.5 * t * t;
        if x < 0.0 || y < 0.0 || x >= w || y >= h {
            continue;
        }
        let glyphs = ["▪", "●", "◆", "▴", "•", "✦"];
        let glyph = glyphs[(i + (ms / 160) as usize) % glyphs.len()];
        let pos = (area.x + x as u16, area.y + y as u16);
        if let Some(cell) = buf.cell_mut(pos) {
            cell.set_symbol(glyph).set_fg(colors[i % colors.len()]);
        }
    }
}

/// A rectangle of at most this size in the middle of `area`.
pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let (w, h) = (width.min(area.width), height.min(area.height));
    Rect {
        x: area.x + (area.width - w) / 2,
        y: area.y + (area.height - h) / 2,
        width: w,
        height: h,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_are_as_wide_as_asked() {
        for (done, total) in [(0, 0), (0, 9), (1, 900), (4, 9), (9, 9), (12, 9)] {
            let bar = bar(10, done, total, Color::Reset);
            let width: usize = bar.iter().map(|s| s.width()).sum();
            assert_eq!(width, 10, "{done}/{total}");
        }
    }

    #[test]
    fn confetti_stays_inside() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 12));
        for ms in (0..4000).step_by(50) {
            confetti(&mut buf, Rect::new(5, 2, 30, 8), ms);
        }
        for y in 0..12 {
            for x in 0..40 {
                let inside = (5..35).contains(&x) && (2..10).contains(&y);
                assert!(inside || buf[(x, y)].symbol() == " ", "{x},{y}");
            }
        }
    }
}
