// Practises: string literal escapes (`\x..`, `\u{..}`), raw strings `r"..."`/`r#"..."#`, byte
// strings `b"..."`, and turning bytes back into a `&str` with `std::str::from_utf8`.
// RBE: Std library types → Strings (Literals and escapes)
//
// TODO (1): in the `predict` test, replace the 0s with what you expect, then run it.
// TODO (2): write `WINDOWS_PATH` and `QUOTE` as raw strings so they need no backslash escapes.
// TODO (3): fill in the `todo!()`s.

// Should hold: C:\Users\new\table.txt
const WINDOWS_PATH: &str = "";
// Should hold: He said "hi" and left.
const QUOTE: &str = "";

// PNG files start with the bytes 0x89 'P' 'N' 'G'. Compare against a byte string literal.
fn is_png(bytes: &[u8]) -> bool {
    todo!()
}

// `Some(text)` if the bytes are valid UTF-8, `None` otherwise.
fn decode(bytes: &[u8]) -> Option<&str> {
    todo!()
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
        assert_eq!(rust.len(), 0);
        assert_eq!(reals.len(), 0); // bytes, in UTF-8
        assert_eq!(reals.chars().count(), 0);
        assert_eq!(b"rust"[0], 0); // the byte value of 'r'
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
