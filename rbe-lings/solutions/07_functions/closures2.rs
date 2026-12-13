fn count_calls() -> i32 {
    let mut count = 0;
    // The closure holds `&mut count`, and calling it mutates that state, so the closure binding
    // itself must be `mut`.
    let mut inc = || count += 1;
    inc();
    inc();
    inc();
    count
}

fn contains_one() -> (bool, usize) {
    let haystack = [1, 2, 3];
    // Without `move`, the closure captures the least it needs: here a `&haystack`.
    let contains = |needle| haystack.contains(needle);
    let found = contains(&1);
    (found, haystack.len())
}

fn copy_into_closure() -> (i32, i32) {
    let mut n = 1;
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
        // The closure owns a copy of `n` that starts at 1 and grows to 11, then 21. The outer
        // `n` was never touched.
        assert_eq!(copy_into_closure(), (1, 21));
    }
}
