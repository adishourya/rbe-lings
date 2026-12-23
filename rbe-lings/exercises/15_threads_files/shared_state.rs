use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

// TODO:
// - `count_words(texts)`: how often each word is there in all texts together. One thread for each
//   text, and all of them add to one shared map.
// - `sell(stock, buyers)`: each buyer is a thread and wants one ticket. Gives back how many got
//   one. It must never be more than there are.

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
