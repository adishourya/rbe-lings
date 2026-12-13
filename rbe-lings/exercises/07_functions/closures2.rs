// Practises: how closures capture: by `&`, by `&mut`, or by value, and what `move` changes.
// RBE: Functions → Closures → Capturing

fn count_calls() -> i32 {
    let mut count = 0;
    // TODO: this closure stores a `&mut count`, so calling it mutates state. What does the
    // binding `inc` need for that? Fix the error.
    let inc = || count += 1;
    inc();
    inc();
    inc();
    // `inc` is not used any more, so the mutable borrow has ended and `count` can be read again.
    count
}

fn contains_one() -> (bool, usize) {
    let haystack = [1, 2, 3];
    // TODO: `move` forces the closure to take `haystack` by value, so it can't be used below.
    // `contains` only needs to read it. Fix the error.
    let contains = move |needle| haystack.contains(needle);
    let found = contains(&1);
    (found, haystack.len())
}

fn copy_into_closure() -> (i32, i32) {
    let mut n = 1;
    // `i32` is `Copy`: `move` copies `n` into the closure. The closure changes its own copy.
    let mut add_ten = move || {
        n += 10;
        n
    };
    add_ten();
    let inside = add_ten();
    (n, inside)
}

fn main() {
    println!(
        "{} {:?} {:?}",
        count_calls(),
        contains_one(),
        copy_into_closure()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(count_calls(), 3);
    }

    #[test]
    fn contains() {
        assert_eq!(contains_one(), (true, 3));
    }

    #[test]
    fn copies() {
        // TODO: predict the values of `n` and `inside` before you run it, then replace the 0s.
        assert_eq!(copy_into_closure(), (0, 0));
    }
}
