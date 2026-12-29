fn age_group(age: u32) -> String {
    // `n @ range` tests the range and still gives us the value to use in the arm.
    match age {
        0 => "newborn".to_string(),
        n @ 1..=12 => format!("child ({n})"),
        n @ 13..=19 => format!("teen ({n})"),
        n => format!("adult ({n})"),
    }
}

fn lucky(n: Option<u32>) -> String {
    match n {
        Some(n @ (7 | 13)) => format!("lucky {n}"),
        Some(n) => format!("just {n}"),
        None => "nothing".to_string(),
    }
}

fn main() {
    println!("{} {}", age_group(15), lucky(Some(13)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups() {
        assert_eq!(age_group(0), "newborn");
        assert_eq!(age_group(12), "child (12)");
        assert_eq!(age_group(13), "teen (13)");
        assert_eq!(age_group(40), "adult (40)");
    }

    #[test]
    fn luck() {
        assert_eq!(lucky(Some(7)), "lucky 7");
        assert_eq!(lucky(Some(13)), "lucky 13");
        assert_eq!(lucky(Some(8)), "just 8");
        assert_eq!(lucky(None), "nothing");
    }
}
