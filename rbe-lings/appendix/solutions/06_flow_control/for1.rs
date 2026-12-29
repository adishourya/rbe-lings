fn sum_odd_squares(n: u32) -> u32 {
    let mut total = 0;
    // `..=` includes n itself; `1..n` would stop one short.
    for i in 1..=n {
        if i % 2 == 1 {
            total += i * i;
        }
    }
    total
}

fn shout(names: &mut [String]) {
    // `iter_mut` yields `&mut String`, so we can assign through it.
    for name in names.iter_mut() {
        *name = name.to_uppercase();
    }
}

fn measure(words: Vec<String>) -> (usize, usize) {
    let mut total = 0;
    // `iter` only borrows, so `words` is still ours after the loop.
    for word in words.iter() {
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
