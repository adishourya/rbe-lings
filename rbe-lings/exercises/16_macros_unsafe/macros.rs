use std::collections::HashMap;

// TODO:
// - `map!{ "tea" => 350, "cake" => 405 }` makes a HashMap. A comma at the end is allowed, and so
//   is nothing at all.
// - `check!(condition, "message")`: gives back from the function with Err(String::from("message"))
//   if the condition is false. (That's something no function can do.)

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
