// Practises: `Option`: handling `None` explicitly with `match`, or bluntly with `unwrap`.
// RBE: Error handling → Option & unwrap

// The explicit way: every case is handled, nothing can panic.
fn give_adult(drink: Option<&str>) -> String {
    match drink {
        Some("lemonade") => "Yuck! Too sugary.".to_string(),
        Some(inner) => format!("{inner}? How nice."),
        None => "No drink? Oh well.".to_string(),
    }
}

// The blunt way: `unwrap` panics on `None`.
fn drink(drink: Option<&str>) -> String {
    let inside = drink.unwrap();
    format!("I love {inside}s!!!!!")
}

fn parse_answer(s: &str) -> Option<bool> {
    // `None` is a normal answer here ("I don't understand"), not a crash.
    match s {
        "yes" | "y" => Some(true),
        "no" | "n" => Some(false),
        _ => None,
    }
}

fn main() {
    println!("{}", give_adult(Some("water")));
    println!("{}", give_adult(None));
    println!("{}", drink(Some("coffee")));
    println!("{:?}", parse_answer("y"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adult() {
        assert_eq!(give_adult(Some("water")), "water? How nice.");
        assert_eq!(give_adult(Some("lemonade")), "Yuck! Too sugary.");
        assert_eq!(give_adult(None), "No drink? Oh well.");
    }

    #[test]
    fn answers() {
        assert_eq!(parse_answer("yes"), Some(true));
        assert_eq!(parse_answer("n"), Some(false));
        assert_eq!(parse_answer("maybe"), None);
    }

    #[test]
    fn drink_some() {
        assert_eq!(drink(Some("tea")), "I love teas!!!!!");
    }

    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn drink_none() {
        drink(None);
    }
}
