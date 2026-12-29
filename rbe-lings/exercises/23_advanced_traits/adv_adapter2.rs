// GOAL
//   Practise an adapter that stores a closure (`struct TakeUntil<I, P>` with `P: FnMut`), the
//   `FusedIterator` marker, and an extension trait carrying more than one adapter.
//
//   `take_until(pred)` is like `take_while`, but *inclusive*: it yields items up to and including
//   the first one for which `pred` is true, then stops for good.
//   On the items 1, 3, 4, 5, `take_until(is_even)` yields 1, 3, 4.
//
//   `chunked(n)` groups items into `Vec`s of n (the last one may be shorter).
//
// DO
//   1. Write `TakeUntil::next`. After the matching item, never touch `inner` again (that's what
//      makes it fused).
//   2. Write `Chunked::next` and `Chunked::size_hint` (exact when the inner hint is).
//   3. Add `take_until` and `chunked` to `IterExt`. `chunked(0)` should panic with a message
//      containing "chunk size".
//   4. Mark `TakeUntil` as a `FusedIterator` (it's an empty impl, with bounds).
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   ["parse", "until", "the", "STOP"]
//   [1, 2, 3]
//   [4, 5, 6]
//   [7]
//
// `rbe` also runs the tests at the bottom of this file.

use std::iter::FusedIterator;

struct TakeUntil<I, P> {
    inner: I,
    pred: P,
    done: bool,
}

struct Chunked<I> {
    inner: I,
    size: usize,
}

impl<I, P> Iterator for TakeUntil<I, P>
where
    I: Iterator,
    P: FnMut(&I::Item) -> bool,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        todo!()
    }
}

impl<I: Iterator> Iterator for Chunked<I> {
    type Item = Vec<I::Item>;

    fn next(&mut self) -> Option<Vec<I::Item>> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

trait IterExt: Iterator + Sized {}

impl<I: Iterator> IterExt for I {}

fn assert_fused<T: FusedIterator>(_: &T) {}

fn main() {
    let words = "parse until the STOP marker and ignore the rest".split(' ');
    let head: Vec<&str> = words.take_until(|w| *w == "STOP").collect();
    println!("{head:?}");
    for row in (1..=7).chunked(3) {
        println!("{row:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_until_is_inclusive_and_stops() {
        let mut seen = 0;
        let v: Vec<i32> = [1, 3, 4, 5, 6]
            .into_iter()
            .inspect(|_| seen += 1)
            .take_until(|x| x % 2 == 0)
            .collect();
        assert_eq!(v, [1, 3, 4]);
        assert_eq!(seen, 3);
        let none: Vec<u8> = [1u8, 3].into_iter().take_until(|_| false).collect();
        assert_eq!(none, [1, 3]);
    }

    #[test]
    fn fused() {
        // A source that "wakes up" again after a None: TakeUntil must not.
        let mut flip = false;
        let source = std::iter::from_fn(|| {
            flip = !flip;
            Some(flip)
        });
        let mut it = source.take_until(|b| *b);
        assert_fused(&it);
        assert_eq!(it.next(), Some(true));
        assert_eq!(it.next(), None);
        assert_eq!(it.next(), None);
    }

    #[test]
    fn chunks() {
        let c: Vec<Vec<i32>> = (1..=7).chunked(3).collect();
        assert_eq!(c, [vec![1, 2, 3], vec![4, 5, 6], vec![7]]);
        assert_eq!((1..=6).chunked(2).size_hint(), (3, Some(3)));
        assert_eq!((1..=7).chunked(3).size_hint(), (3, Some(3)));
        assert_eq!((0..0).chunked(3).size_hint(), (0, Some(0)));
        assert_eq!((0..).chunked(4).size_hint(), (usize::MAX / 4 + 1, None));
        assert_eq!("ab".chars().chunked(5).next(), Some(vec!['a', 'b']));
    }

    #[test]
    #[should_panic(expected = "chunk size")]
    fn zero_chunk() {
        let _ = (0..3).chunked(0);
    }
}
