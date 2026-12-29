// Practises: `and_then` for chaining steps that themselves return an `Option`.
// RBE: Error handling → Option & unwrap → Combinators: and_then

#[derive(Debug, Clone, Copy, PartialEq)]
enum Food {
    CordonBleu,
    Steak,
    Sushi,
}

#[derive(Debug)]
enum Day {
    Monday,
    Tuesday,
}

fn have_ingredients(food: Food) -> Option<Food> {
    match food {
        Food::Sushi => None,
        _ => Some(food),
    }
}

fn have_recipe(food: Food) -> Option<Food> {
    match food {
        Food::CordonBleu => None,
        _ => Some(food),
    }
}

// TODO: these two functions don't compile: "expected `Option<...>`, found `Option<Option<...>>`".
// Read the error, then fix each one by changing a single word.
fn cookable(food: Food) -> Option<Food> {
    have_recipe(food).map(have_ingredients)
}

fn first_digit(s: &str) -> Option<u32> {
    // `to_digit` returns an `Option<u32>`: `None` if the char isn't a digit.
    s.chars().next().map(|c| c.to_digit(10))
}

fn eat(food: Food, day: Day) -> String {
    match cookable(food) {
        Some(food) => format!("Yay! On {day:?} we get to eat {food:?}."),
        None => format!("Oh no. We don't get to eat on {day:?}?"),
    }
}

fn main() {
    println!("{}", eat(Food::Steak, Day::Monday));
    println!("{}", eat(Food::Sushi, Day::Tuesday));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooking() {
        assert_eq!(cookable(Food::Steak), Some(Food::Steak));
        assert_eq!(cookable(Food::Sushi), None);
        assert_eq!(cookable(Food::CordonBleu), None);
        assert_eq!(
            eat(Food::Steak, Day::Monday),
            "Yay! On Monday we get to eat Steak."
        );
    }

    #[test]
    fn digits() {
        assert_eq!(first_digit("7up"), Some(7));
        assert_eq!(first_digit("up7"), None);
        assert_eq!(first_digit(""), None);
    }
}
