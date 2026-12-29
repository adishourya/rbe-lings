// GOAL
//   Write two macros with `macro_rules!`.
//
// DO
//   1. Write `map!`: `map! { "tea" => 350, "cake" => 405 }` makes a HashMap with these pairs. A
//      comma after the last pair is allowed, and so is nothing at all.
//   2. Write `check!(condition, "message")`: if the condition is false, the function that uses it
//      gives back `Err(String::from("message"))` right away. If it's true, nothing happens.
//   3. In `order`, use `check!` twice, before the last line: "no cups" if `cups` isn't above 0,
//      and "too expensive" if 300 a cup is more than `money`.
//
// RULES
//   - Both macros must be above the place where they're used.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Some(350)
//   Ok(400) Err("no cups") Err("too expensive")
//
// `rbe` also runs the tests at the bottom of this file.

use std::collections::HashMap;

fn order(cups: i32, money: i32) -> Result<i32, String> {
    // TODO: use `check!` here. "no cups" if cups isn't above 0, "too expensive" if 300 a cup is
    // more than `money`.
    Ok(money - cups * 300)
}

fn main() {
    let prices = map! { "tea" => 350, "cake" => 405 };
    println!("{:?}", prices.get("tea"));
    println!(
        "{:?} {:?} {:?}",
        order(2, 1000),
        order(0, 1000),
        order(4, 1000)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let prices = map! { "tea" => 350, "cake" => 200 + 205, };
        assert_eq!(
            (prices.get("tea"), prices.get("cake")),
            (Some(&350), Some(&405))
        );
        let empty: HashMap<i32, i32> = map! {};
        assert!(empty.is_empty());
        assert_eq!(order(2, 1000), Ok(400));
        assert_eq!(order(0, 1000), Err(String::from("no cups")));
        assert_eq!(order(4, 1000), Err(String::from("too expensive")));
    }
}
