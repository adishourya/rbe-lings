// Raw strings take backslashes literally; add `#`s when the text itself contains a `"`.
const WINDOWS_PATH: &str = r"C:\Users\new\table.txt";
const QUOTE: &str = r#"He said "hi" and left."#;

fn is_png(bytes: &[u8]) -> bool {
    // A byte string literal is a `&[u8; N]`, so it compares directly against byte slices.
    bytes.starts_with(b"\x89PNG")
}

fn decode(bytes: &[u8]) -> Option<&str> {
    // No copy: the `&str` borrows the same bytes, once they are checked to be UTF-8.
    std::str::from_utf8(bytes).ok()
}

fn main() {
    println!("{WINDOWS_PATH}\n{QUOTE}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predict() {
        let rust = "\x52\x75\x73\x74";
        let reals = "\u{211D}"; // ℝ
        assert_eq!(rust.len(), 4);
        // `len` counts bytes: ℝ (U+211D) takes 3 bytes in UTF-8, but it is one char.
        assert_eq!(reals.len(), 3);
        assert_eq!(reals.chars().count(), 1);
        assert_eq!(b"rust"[0], 114);
        assert_eq!(rust, "Rust");
    }

    #[test]
    fn raw_strings() {
        assert_eq!(WINDOWS_PATH.len(), 22);
        assert!(WINDOWS_PATH.ends_with("\\table.txt"));
        assert_eq!(QUOTE, "He said \"hi\" and left.");
    }

    #[test]
    fn bytes() {
        assert!(is_png(b"\x89PNG\r\n\x1a\n...."));
        assert!(!is_png(b"GIF89a"));
        assert!(!is_png(b""));
        assert_eq!(decode(b"caf\xc3\xa9"), Some("café"));
        assert_eq!(decode(b"\xff\xfe"), None);
    }
}
