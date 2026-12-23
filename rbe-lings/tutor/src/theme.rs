//! Colours, in one place, and whether to animate.
//!
//! On terminals that announce 24-bit colour the course has its own palette; elsewhere, and in
//! plain mode (`RBE_PLAIN=1`), it uses the terminal's own 16 colours. Plain mode also turns all
//! animation off.

use ratatui::style::Color;
use std::sync::OnceLock;

/// Plain mode: no animation, and the terminal's own colours.
pub fn plain() -> bool {
    static PLAIN: OnceLock<bool> = OnceLock::new();
    *PLAIN.get_or_init(|| std::env::var("RBE_PLAIN").is_ok_and(|v| !v.is_empty() && v != "0"))
}

fn rich() -> bool {
    static RICH: OnceLock<bool> = OnceLock::new();
    *RICH.get_or_init(|| {
        let truecolor = std::env::var("COLORTERM")
            .is_ok_and(|v| v.contains("truecolor") || v.contains("24bit"));
        truecolor && !plain()
    })
}

fn pick(rgb: (u8, u8, u8), fallback: Color) -> Color {
    if rich() {
        Color::Rgb(rgb.0, rgb.1, rgb.2)
    } else {
        fallback
    }
}

/// Rust's orange: headings, the brand, whatever is most important.
pub fn accent() -> Color {
    pick((0xf0, 0x7b, 0x45), Color::Magenta)
}
/// Stars, XP and things to notice.
pub fn gold() -> Color {
    pick((0xe9, 0xb8, 0x44), Color::Yellow)
}
pub fn good() -> Color {
    pick((0x7f, 0xc0, 0x7a), Color::Green)
}
pub fn bad() -> Color {
    pick((0xe5, 0x6b, 0x6f), Color::Red)
}
/// Keys, focus, links to follow.
pub fn info() -> Color {
    pick((0x5f, 0xb8, 0xc4), Color::Cyan)
}
/// Smaller headings.
pub fn cool() -> Color {
    pick((0x7a, 0xa2, 0xd6), Color::Blue)
}
/// Borders and side notes.
pub fn dim() -> Color {
    pick((0x86, 0x7e, 0x86), Color::DarkGray)
}
/// The background of a selected row.
pub fn selected() -> Color {
    pick((0x45, 0x39, 0x3a), Color::DarkGray)
}

/// `a` to `b` as `t` goes from 0 to 1, for shimmers. Without 24-bit colour: `a`.
pub fn blend(a: Color, b: Color, t: f32) -> Color {
    match (a, b) {
        (Color::Rgb(r, g, u), Color::Rgb(x, y, z)) => {
            let mix = |p: u8, q: u8| (p as f32 + (q as f32 - p as f32) * t.clamp(0.0, 1.0)) as u8;
            Color::Rgb(mix(r, x), mix(g, y), mix(u, z))
        }
        _ => a,
    }
}
