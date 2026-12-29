// GOAL
//   Let several threads change the same thing, one at a time.
//
// DO
//   1. Write `count_words(texts)`: it takes a `Vec<String>` and gives back a
//      `HashMap<String, i32>` with how often each word is in all texts together. Start one thread
//      for each text, and let all of them add to one shared map.
//   2. Write `sell(stock, buyers)`: it takes two i32. Each buyer is a thread that wants one
//      ticket, and there are `stock` tickets. Give back how many buyers got one, as an i32. That
//      must never be more than `stock`.
//
// RULES
//   - Share the map and the tickets with a `Mutex`.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Some(3) 3
//
// `rbe` also runs the tests at the bottom of this file.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counts = count_words(vec![String::from("tea cake"), String::from("tea tea")]);
    println!("{:?} {}", counts.get("tea"), sell(3, 10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let counts = count_words(vec![
            String::from("tea cake"),
            String::from("tea tea"),
            String::new(),
        ]);
        assert_eq!(
            (counts.get("tea"), counts.get("cake"), counts.len()),
            (Some(&3), Some(&1), 2)
        );
        for _ in 0..50 {
            assert_eq!(sell(3, 10), 3);
        }
        assert_eq!(sell(10, 4), 4);
    }
}
