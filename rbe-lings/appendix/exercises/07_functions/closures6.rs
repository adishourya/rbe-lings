// Practises: closures in `std`: `Iterator::any`, `Iterator::find` and `Iterator::position`, and
// the references that `iter()` hands to your closure.
// RBE: Functions → Closures → Examples in std → Iterator::any, Searching through iterators
//
// Remember: `iter()` yields `&T`, `into_iter()` on a `Vec` yields `T`. `any` passes each item to
// the closure; `find` passes a *reference* to each item, so with `iter()` that is `&&T`.

// Is any number negative? Use `.iter().any(...)`.
fn has_negative(xs: &[i32]) -> bool {
    todo!()
}

// The first even number, if any.
fn first_even(xs: &[i32]) -> Option<i32> {
    // TODO: this doesn't compile: `x` here is a `&&i32`. Destructure it in the closure's
    // parameter (`|&&x| ...`). Then turn the `Option<&i32>` into an `Option<i32>`.
    xs.iter().find(|x| x % 2 == 0)
}

// The index of the first zero. `position` gives you the index; its closure gets the item itself.
fn index_of_zero(xs: &[i32]) -> Option<usize> {
    todo!()
}

// Consume the words and return the first one that starts with `prefix`, giving the caller the
// owned `String`. `into_iter()` yields `String`s, so `find`'s closure gets a `&String`.
fn take_first_with(words: Vec<String>, prefix: &str) -> Option<String> {
    todo!()
}

fn main() {
    let xs = [3, -1, 0, 4];
    println!(
        "{} {:?} {:?}",
        has_negative(&xs),
        first_even(&xs),
        index_of_zero(&xs)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any() {
        assert!(has_negative(&[1, -2, 3]));
        assert!(!has_negative(&[1, 2, 3]));
        assert!(!has_negative(&[]));
    }

    #[test]
    fn find() {
        assert_eq!(first_even(&[1, 3, 6, 8]), Some(6));
        assert_eq!(first_even(&[1, 3]), None);
    }

    #[test]
    fn position() {
        assert_eq!(index_of_zero(&[5, 0, 0]), Some(1));
        assert_eq!(index_of_zero(&[5]), None);
    }

    #[test]
    fn owned() {
        let words = vec![
            "apple".to_string(),
            "banana".to_string(),
            "blueberry".to_string(),
        ];
        assert_eq!(take_first_with(words, "b"), Some("banana".to_string()));
        assert_eq!(take_first_with(vec![], "b"), None);
    }
}
