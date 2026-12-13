// Practises: match guards (`pattern if condition`), and how the compiler ignores guards when it
// checks that a match is exhaustive.
// RBE: match → Guards

fn sign(n: i32) -> &'static str {
    // TODO: this doesn't compile, even though every i32 is covered. The compiler doesn't look
    // inside guards, so to it the last arm only covers 0. Change one pattern so the match is
    // exhaustive in the compiler's eyes.
    match n {
        x if x > 0 => "positive",
        x if x < 0 => "negative",
        0 => "zero",
    }
}

fn compare(pair: (i32, i32)) -> &'static str {
    // TODO: "equal" if both are the same, "opposite" if they add up to 0, "first is bigger" if the
    // first is bigger, otherwise "second is bigger". Arms are tried in order: (0, 0) is "equal".
    todo!()
}

fn main() {
    println!("{} {}", sign(-3), compare((2, -2)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs() {
        assert_eq!(sign(5), "positive");
        assert_eq!(sign(-5), "negative");
        assert_eq!(sign(0), "zero");
    }

    #[test]
    fn comparisons() {
        assert_eq!(compare((3, 3)), "equal");
        assert_eq!(compare((0, 0)), "equal");
        assert_eq!(compare((4, -4)), "opposite");
        assert_eq!(compare((5, 1)), "first is bigger");
        assert_eq!(compare((1, 5)), "second is bigger");
    }
}
