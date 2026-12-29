// Practises: `for` over ranges (`a..b`, `a..=b`) and over collections with `iter`,
// `iter_mut` and `into_iter`.
// RBE: Flow of Control → for and range

// 1² + 3² + 5² + ... for every odd number from 1 up to and including n.
fn sum_odd_squares(n: u32) -> u32 {
    let mut total = 0;
    // TODO: loop over an inclusive range and add the squares of the odd numbers.
    total
}

fn shout(names: &mut [String]) {
    // TODO: this doesn't compile: `iter()` hands out shared references, which can't be written
    // through. Use the iterator that hands out mutable ones.
    for name in names.iter() {
        *name = name.to_uppercase();
    }
}

// Returns (total length of all the words, number of words).
fn measure(words: Vec<String>) -> (usize, usize) {
    let mut total = 0;
    // TODO: `into_iter()` consumes `words`, so `words.len()` below is a use after move.
    // Borrow the vector instead.
    for word in words.into_iter() {
        total += word.len();
    }
    (total, words.len())
}

fn main() {
    let mut names = vec!["ferris".to_string()];
    shout(&mut names);
    println!(
        "{} {:?} {:?}",
        sum_odd_squares(5),
        names,
        measure(names.clone())
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_squares() {
        assert_eq!(sum_odd_squares(5), 1 + 9 + 25);
        assert_eq!(sum_odd_squares(6), 35);
        assert_eq!(sum_odd_squares(0), 0);
    }

    #[test]
    fn shouting() {
        let mut names = vec!["bob".to_string(), "Frank".to_string()];
        shout(&mut names);
        assert_eq!(names, ["BOB", "FRANK"]);
    }

    #[test]
    fn measuring() {
        let words = vec!["to".to_string(), "be".to_string(), "or".to_string()];
        assert_eq!(measure(words), (6, 3));
    }
}
