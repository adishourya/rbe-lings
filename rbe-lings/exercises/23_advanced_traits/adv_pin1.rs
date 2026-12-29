// GOAL
//   Practise a self-referential struct (a raw pointer into its own heap-pinned data),
//   `PhantomPinned` to make it `!Unpin`, `Box::pin`, and `self: Pin<&Self>` methods.
//
//   `Line` owns a fixed buffer of text and remembers where its current word starts and how long it
//   is, as a raw pointer into `self.buf`. It's only sound because a `Line` never moves after the
//   pointer is set: it is created pinned and only handed out as `Pin<Box<Line>>`.
//
// DO
//   1. Write `Line::new`: copy `text` into `buf` (at most 32 bytes, ASCII only, pad with spaces),
//      pin it on the heap, THEN point `word` at the first word of the pinned buffer (see
//      `word_at`).
//   2. Write `current`, which turns `word`/`word_len` back into a `&str` (unsafe: explain in a
//      `// SAFETY:` comment why it's fine).
//   3. Write `advance`, which moves `word` to the next word, or returns false at the end. It needs
//      `Pin<&mut Self>`: use `get_unchecked_mut` (unsafe) to write the fields, without moving
//      anything.
//
// RULES
//   - Leave `main` and the tests as they are.
//   - Write a `// SAFETY:` comment at each `unsafe` block of yours that says why it's right.
//     (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   the
//   quick
//   brown
//   fox
//
// `rbe` also runs the tests at the bottom of this file.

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
        todo!()
    }

    fn current(self: Pin<&Self>) -> &str {
        todo!()
    }

    fn advance(self: Pin<&mut Self>) -> bool {
        todo!()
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
