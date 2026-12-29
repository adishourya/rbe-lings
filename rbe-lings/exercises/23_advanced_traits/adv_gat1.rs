// GOAL
//   Practise a generic associated type with a lifetime (`type Item<'a> where Self: 'a`) to write a
//   *lending* iterator, whose items borrow from the iterator itself.
//
//   `WindowsMut` hands out overlapping `&mut` windows of a buffer: [0..size], then [1..size+1],
//   and so on. A plain `Iterator` can't do that safely; a lending iterator can, because each
//   window is only valid until the next call to `next`.
//
// DO
//   1. Write `WindowsMut::next`. Return `None` once the window would run past the end (and also
//      for a window size of 0, which would never end).
//   2. Write `smooth`, which replaces every middle element of a 3-window with the average of the
//      window (integer division), in place, left to right. Because it runs left to right, each
//      window already sees the smoothed value of its left neighbour.
//   3. `count_windows` counts the windows using only the `LendingIterator` trait.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [0, 3, 4, 4, 4, 9]
//
// `rbe` also runs the tests at the bottom of this file.

trait LendingIterator {
    type Item<'a>
    where
        Self: 'a;

    fn next(&mut self) -> Option<Self::Item<'_>>;
}

struct WindowsMut<'s, T> {
    buf: &'s mut [T],
    size: usize,
    start: usize,
}

fn windows_mut<T>(buf: &mut [T], size: usize) -> WindowsMut<'_, T> {
    WindowsMut {
        buf,
        size,
        start: 0,
    }
}

impl<'s, T> LendingIterator for WindowsMut<'s, T> {
    type Item<'a>
        = &'a mut [T]
    where
        Self: 'a;

    fn next(&mut self) -> Option<&mut [T]> {
        todo!()
    }
}

fn smooth(values: &mut [i32]) {
    todo!()
}

fn count_windows<L: LendingIterator>(mut iter: L) -> usize {
    todo!()
}

fn main() {
    let mut signal = [0, 9, 0, 9, 0, 9];
    smooth(&mut signal);
    println!("{signal:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_overlap() {
        let mut data = [1, 2, 3, 4];
        let mut w = windows_mut(&mut data, 2);
        assert_eq!(w.next(), Some(&mut [1, 2][..]));
        let second = w.next().unwrap();
        second[1] = 30; // writes through to `data`
        assert_eq!(w.next(), Some(&mut [30, 4][..]));
        assert_eq!(w.next(), None);
        assert_eq!(w.next(), None);
        assert_eq!(data, [1, 2, 30, 4]);
    }

    #[test]
    fn edge_sizes() {
        let mut data = [1, 2, 3];
        assert_eq!(count_windows(windows_mut(&mut data, 3)), 1);
        assert_eq!(count_windows(windows_mut(&mut data, 4)), 0);
        assert_eq!(count_windows(windows_mut(&mut data, 1)), 3);
        assert_eq!(count_windows(windows_mut(&mut data, 0)), 0);
        assert_eq!(count_windows(windows_mut::<u8>(&mut [], 2)), 0);
    }

    #[test]
    fn smoothing() {
        let mut s = [0, 9, 0, 9, 0, 9];
        smooth(&mut s);
        // (0+9+0)/3 = 3, then (3+0+9)/3 = 4, (4+9+0)/3 = 4, (4+0+9)/3 = 4.
        assert_eq!(s, [0, 3, 4, 4, 4, 9]);
        let mut short = [5, 1];
        smooth(&mut short);
        assert_eq!(short, [5, 1]);
    }
}
