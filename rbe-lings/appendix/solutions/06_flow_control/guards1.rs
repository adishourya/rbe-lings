fn sign(n: i32) -> &'static str {
    match n {
        x if x > 0 => "positive",
        x if x < 0 => "negative",
        // We know only 0 can get here, but the compiler doesn't reason about guards,
        // so the last arm has to be a pattern that matches anything.
        _ => "zero",
    }
}

fn compare(pair: (i32, i32)) -> &'static str {
    match pair {
        (a, b) if a == b => "equal",
        (a, b) if a + b == 0 => "opposite",
        (a, b) if a > b => "first is bigger",
        _ => "second is bigger",
    }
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
