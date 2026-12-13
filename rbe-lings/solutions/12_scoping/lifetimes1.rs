fn shortest_name_len() -> usize {
    // The owner now lives in the outer block, so it outlives every use of `shortest`.
    let names = [String::from("Ferris"), String::from("Bo")];
    let shortest: &String;
    {
        shortest = &names[1];
    }
    shortest.len()
}

fn last_square(n: i32) -> i32 {
    // An `i32` is `Copy`: keeping a copy needs no borrow, so there is no lifetime to get wrong.
    let mut last = 0;
    for i in 1..=n {
        let square = i * i;
        last = square;
    }
    last
}

fn main() {
    println!("{} {}", shortest_name_len(), last_square(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlives() {
        assert_eq!(shortest_name_len(), 2);
        assert_eq!(last_square(4), 16);
        assert_eq!(last_square(0), 0);
    }
}
