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

    // The returned slice reborrows `self.buf` through `&mut self`, so it lives only as long
    // as this call's borrow of the iterator: the caller can't hold two windows at once.
    fn next(&mut self) -> Option<&mut [T]> {
        if self.size == 0 {
            return None;
        }
        let window = self.buf.get_mut(self.start..self.start + self.size)?;
        self.start += 1;
        Some(window)
    }
}

fn smooth(values: &mut [i32]) {
    // `while let`, not `for`: `for` needs `Iterator`, which can't express a lending iterator.
    let mut windows = windows_mut(values, 3);
    while let Some(w) = windows.next() {
        w[1] = (w[0] + w[1] + w[2]) / 3;
    }
}

fn count_windows<L: LendingIterator>(mut iter: L) -> usize {
    let mut n = 0;
    // Each item is dropped at the end of the loop body, which ends the borrow of `iter`.
    while iter.next().is_some() {
        n += 1;
    }
    n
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
