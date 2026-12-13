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
        if self.done {
            return None;
        }
        let item = self.inner.next();
        // Stop on the match *and* on exhaustion, so a source that would resume after `None`
        // is never polled again.
        match &item {
            Some(x) if !(self.pred)(x) => {}
            _ => self.done = true,
        }
        item
    }
}

impl<I: Iterator> Iterator for Chunked<I> {
    type Item = Vec<I::Item>;

    fn next(&mut self) -> Option<Vec<I::Item>> {
        let chunk: Vec<I::Item> = self.inner.by_ref().take(self.size).collect();
        (!chunk.is_empty()).then_some(chunk)
    }

    // Every chunk but the last is full, so the count is the item count divided, rounded up.
    fn size_hint(&self) -> (usize, Option<usize>) {
        let (lo, hi) = self.inner.size_hint();
        (lo.div_ceil(self.size), hi.map(|h| h.div_ceil(self.size)))
    }
}

trait IterExt: Iterator + Sized {
    fn take_until<P>(self, pred: P) -> TakeUntil<Self, P>
    where
        P: FnMut(&Self::Item) -> bool,
    {
        TakeUntil {
            inner: self,
            pred,
            done: false,
        }
    }

    // Checked eagerly, in the constructor: a zero size would make `next` return empty chunks
    // forever, and it's better to fail where the mistake is made.
    fn chunked(self, size: usize) -> Chunked<Self> {
        assert!(size > 0, "chunk size must be at least 1");
        Chunked { inner: self, size }
    }
}

impl<I: Iterator> IterExt for I {}

// `done` guarantees `None` forever, whatever `I` does, so no `I: FusedIterator` bound is needed.
impl<I, P> FusedIterator for TakeUntil<I, P>
where
    I: Iterator,
    P: FnMut(&I::Item) -> bool,
{
}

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
