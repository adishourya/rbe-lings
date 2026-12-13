// Practises: binding a matched value to a name with `@`, also inside enum patterns.
// RBE: match → Binding

fn age_group(age: u32) -> String {
    // TODO: 0 gives "newborn", 1 to 12 "child (n)", 13 to 19 "teen (n)", anything else
    // "adult (n)", where n is the age. Use `n @ 1..=12` style patterns to keep the value.
    todo!()
}

fn lucky(n: Option<u32>) -> String {
    // TODO: Some(7) or Some(13) gives "lucky 7" / "lucky 13" (bind the number with
    // `n @ (7 | 13)`); any other Some(n) gives "just n"; None gives "nothing".
    todo!()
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
