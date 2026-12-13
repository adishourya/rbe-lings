use std::marker::PhantomPinned;
use std::pin::Pin;

const CAP: usize = 32;

struct Line {
    buf: [u8; CAP],
    word: *const u8, // start of the current word, inside `buf`
    word_len: usize,
    _pin: PhantomPinned,
}

// (start, len) of the first word in `buf` at or after `from`, if any.
fn word_at(buf: &[u8; CAP], from: usize) -> Option<(usize, usize)> {
    let start = from + buf.get(from..)?.iter().position(|b| *b != b' ')?;
    let len = buf[start..].iter().take_while(|b| **b != b' ').count();
    Some((start, len))
}

impl Line {
    fn new(text: &str) -> Pin<Box<Line>> {
        assert!(text.is_ascii() && text.len() <= CAP);
        let mut buf = [b' '; CAP];
        buf[..text.len()].copy_from_slice(text.as_bytes());
        let mut line = Box::pin(Line {
            buf,
            word: std::ptr::null(),
            word_len: 0,
            _pin: PhantomPinned,
        });
        // Only now is `buf` at its final address. An empty line points at an empty word at 0.
        let (start, len) = word_at(&line.buf, 0).unwrap_or((0, 0));
        // SAFETY: we write two plain fields and move nothing out of the pinned value.
        let this = unsafe { line.as_mut().get_unchecked_mut() };
        this.word = this.buf[start..].as_ptr();
        this.word_len = len;
        line
    }

    fn current(self: Pin<&Self>) -> &str {
        // SAFETY: `word..word + word_len` lies inside `self.buf` (set in `new`/`advance`), the
        // buffer can't have moved since because `Line` is `!Unpin` and only reachable through
        // a `Pin`, and the bytes are ASCII, so valid UTF-8. The returned `&str` borrows `self`,
        // which keeps the buffer alive and unmodified while it's in use.
        unsafe {
            let bytes = std::slice::from_raw_parts(self.word, self.word_len);
            std::str::from_utf8_unchecked(bytes)
        }
    }

    fn advance(self: Pin<&mut Self>) -> bool {
        // SAFETY: we only assign fields through this `&mut`; the `Line` itself isn't moved.
        let this = unsafe { self.get_unchecked_mut() };
        // `offset_from` turns the pointer back into an index; both point into `buf`.
        let start = unsafe { this.word.offset_from(this.buf.as_ptr()) } as usize;
        match word_at(&this.buf, start + this.word_len) {
            Some((next, len)) => {
                this.word = this.buf[next..].as_ptr();
                this.word_len = len;
                true
            }
            None => false,
        }
    }
}

fn main() {
    let mut line = Line::new("the quick brown fox");
    loop {
        println!("{}", line.as_ref().current());
        if !line.as_mut().advance() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(mut line: Pin<Box<Line>>) -> Vec<String> {
        let mut out = vec![line.as_ref().current().to_string()];
        while line.as_mut().advance() {
            out.push(line.as_ref().current().to_string());
        }
        out
    }

    #[test]
    fn walks_words() {
        assert_eq!(words(Line::new("  pin  me down ")), ["pin", "me", "down"]);
        assert_eq!(words(Line::new("x")), ["x"]);
        assert_eq!(words(Line::new("")), [""]);
    }

    #[test]
    fn survives_moving_the_box() {
        let mut a = Line::new("alpha beta");
        let mut b = Line::new("gamma delta");
        a.as_mut().advance();
        let before = a.as_ref().current().as_ptr();
        // Moving and swapping the *boxes* moves pointers, never the `Line`s themselves.
        std::mem::swap(&mut a, &mut b);
        let shelf = [b, a];
        assert_eq!(shelf[0].as_ref().current(), "beta");
        assert_eq!(shelf[0].as_ref().current().as_ptr(), before);
        assert_eq!(shelf[1].as_ref().current(), "gamma");
        // The current word really lives inside the struct's own buffer.
        let buf = shelf[1].buf.as_ptr_range();
        assert!(buf.contains(&shelf[1].as_ref().current().as_ptr()));
    }
}
