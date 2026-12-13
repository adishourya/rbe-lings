// Practises: `match` with literals, `|`, inclusive ranges and `_`; matches must be exhaustive.
// RBE: Flow of Control → match

fn how_many(n: u32) -> &'static str {
    // TODO: this doesn't compile: the match doesn't cover every u32. Add arms so that
    // 10 to 99 is "many" and anything bigger is "lots".
    match n {
        0 => "none",
        1 => "one",
        13 | 666 => "unlucky",
        2..=9 => "several",
    }
}

// 90 and up: 'A'; 80-89: 'B'; 70-79: 'C'; anything else: 'F'.
fn grade(score: u8) -> char {
    // TODO: a `match` on `score` with range patterns.
    todo!()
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
