struct Runs<I: Iterator> {
    inner: I,
    pending: Option<I::Item>, // first item of the next run, already pulled from `inner`
}

impl<I> Iterator for Runs<I>
where
    I: Iterator,
    I::Item: PartialEq,
{
    type Item = (I::Item, usize);

    fn next(&mut self) -> Option<Self::Item> {
        // Start from the leftover item, or (first call) from the inner iterator.
        let first = self.pending.take().or_else(|| self.inner.next())?;
        let mut count = 1;
        for item in self.inner.by_ref() {
            if item == first {
                count += 1;
            } else {
                // This item starts the next run; keep it rather than lose it.
                self.pending = Some(item);
                break;
            }
        }
        Some((first, count))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let (lo, hi) = self.inner.size_hint();
        let extra = usize::from(self.pending.is_some());
        // Any item at all means at least one run; every item could start its own run.
        let lower = usize::from(lo > 0 || extra > 0);
        (lower, hi.and_then(|h| h.checked_add(extra)))
    }
}

// `Sized` because `runs` takes `self` by value and stores it in the struct.
trait RunsExt: Iterator + Sized {
    fn runs(self) -> Runs<Self> {
        Runs {
            inner: self,
            pending: None,
        }
    }
}

// Empty body: the default method does the work, for every iterator at once.
impl<I> RunsExt for I
where
    I: Iterator,
    I::Item: PartialEq,
{
}

fn main() {
    let encoded: String = "aaabccccd"
        .chars()
        .runs()
        .map(|(c, n)| format!("{n}{c}"))
        .collect();
    println!("{encoded}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes() {
        let v: Vec<(char, usize)> = "aaabcc".chars().runs().collect();
        assert_eq!(v, [('a', 3), ('b', 1), ('c', 2)]);
        assert_eq!(
            [1, 1, 2, 1].iter().runs().collect::<Vec<_>>(),
            [(&1, 2), (&2, 1), (&1, 1)]
        );
        assert_eq!(std::iter::empty::<u8>().runs().next(), None);
    }

    #[test]
    fn is_lazy() {
        let mut pulled = Vec::new();
        let mut runs = [5, 5, 6, 7, 7]
            .into_iter()
            .inspect(|x| pulled.push(*x))
            .runs();
        assert_eq!(runs.next(), Some((5, 2)));
        // The run of 5s only ends when the 6 shows up, and nothing beyond it is pulled.
        drop(runs);
        assert_eq!(pulled, [5, 5, 6]);
    }

    #[test]
    fn hints() {
        let runs = [1, 2, 2, 3].into_iter().runs();
        assert_eq!(runs.size_hint(), (1, Some(4)));
        let mut runs = [1, 2, 2, 3].into_iter().runs();
        runs.next(); // now `pending` holds the 2 and two items are left inside
        assert_eq!(runs.size_hint(), (1, Some(3)));
        assert_eq!(std::iter::empty::<u8>().runs().size_hint(), (0, Some(0)));
        let unknown = (0..).filter(|x| x % 2 == 0).runs();
        assert_eq!(unknown.size_hint(), (0, None));
    }
}
