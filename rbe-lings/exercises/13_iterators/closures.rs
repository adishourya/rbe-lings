// TODO: fill in the closures.

fn sorted_by_price(mut items: Vec<(&str, i32)>) -> Vec<(&str, i32)> {
    // Cheapest first.
    items.sort_by_key(|item| item.0);
    items
}

fn closest_to(mut numbers: Vec<i32>, wanted: i32) -> Vec<i32> {
    // The closest to `wanted` first. The closure can use `wanted`. `.abs()` drops a minus sign.
    numbers
}

/// How many cups until the money is gone? Each call of `buy` takes one cup's price off `money`.
fn cups(mut money: i32, price: i32) -> i32 {
    let mut cups = 0;
    // TODO: a closure `buy` that changes both `money` and `cups`, and gives back whether there's
    // enough for one more. while buy() {}
    cups
}

fn main() {
    println!("{:?}", sorted_by_price(vec![("cake", 405), ("tea", 350)]));
    println!("{:?} {}", closest_to(vec![1, 9, 5], 6), cups(1000, 300));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(
            sorted_by_price(vec![("cake", 405), ("tea", 350)]),
            vec![("tea", 350), ("cake", 405)]
        );
        assert_eq!(closest_to(vec![1, 9, 5], 6), vec![5, 9, 1]);
        assert_eq!(cups(1000, 300), 3);
        assert_eq!(cups(100, 300), 0);
    }
}
