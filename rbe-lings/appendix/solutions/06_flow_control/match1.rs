fn how_many(n: u32) -> &'static str {
    match n {
        0 => "none",
        1 => "one",
        13 | 666 => "unlucky",
        2..=9 => "several",
        10..=99 => "many",
        // `_` catches everything the earlier arms didn't, which makes the match exhaustive.
        _ => "lots",
    }
}

fn grade(score: u8) -> char {
    // Arms are tried top to bottom, so `90..` can't be reached by a score below 90.
    match score {
        90.. => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        _ => 'F',
    }
}

fn main() {
    println!("{} {}", how_many(42), grade(85));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts() {
        assert_eq!(how_many(0), "none");
        assert_eq!(how_many(1), "one");
        assert_eq!(how_many(2), "several");
        assert_eq!(how_many(13), "unlucky");
        assert_eq!(how_many(666), "unlucky");
        assert_eq!(how_many(9), "several");
        assert_eq!(how_many(10), "many");
        assert_eq!(how_many(99), "many");
        assert_eq!(how_many(100), "lots");
    }

    #[test]
    fn grades() {
        assert_eq!(grade(100), 'A');
        assert_eq!(grade(90), 'A');
        assert_eq!(grade(89), 'B');
        assert_eq!(grade(70), 'C');
        assert_eq!(grade(12), 'F');
    }
}
