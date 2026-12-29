// GOAL
//   Practise writing an iterator adapter (a struct wrapping an inner iterator, plus its `Iterator`
//   impl) and an extension trait with a blanket impl, so it chains like `.map()`.
//
//   `runs` does run-length encoding lazily: "aaabcc".chars().runs() yields ('a', 3), ('b', 1),
//   ('c', 2).
//
// DO
//   1. Write `Runs::next`. It must stay lazy: pull from `inner` only as far as needed to finish
//      the current run (the first item of the NEXT run goes into `pending`).
//   2. Write the `RunsExt` trait with a `runs` method (default body), and a blanket impl for every
//      iterator whose items are `PartialEq`.
//   3. `size_hint`: a run yields at least... and at most... (see the test). Use the inner
//      iterator's own `size_hint`, and remember `pending`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   3a1b4c1d
//
// `rbe` also runs the tests at the bottom of this file.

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
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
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
