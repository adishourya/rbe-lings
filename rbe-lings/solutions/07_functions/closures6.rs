fn has_negative(xs: &[i32]) -> bool {
    // `any` hands each `&i32` to the closure; `|&x|` copies the number out.
    xs.iter().any(|&x| x < 0)
}

fn first_even(xs: &[i32]) -> Option<i32> {
    // `iter()` yields `&i32`, and `find` passes a reference to that: `&&i32`. Two `&`s in the
    // pattern peel both off. `copied` turns the found `&i32` into an `i32`.
    xs.iter().find(|&&x| x % 2 == 0).copied()
}

fn index_of_zero(xs: &[i32]) -> Option<usize> {
    xs.iter().position(|&x| x == 0)
}

fn take_first_with(words: Vec<String>, prefix: &str) -> Option<String> {
    // `into_iter` moves the strings out of the vector, so the found one can be returned as is.
    words.into_iter().find(|w| w.starts_with(prefix))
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
