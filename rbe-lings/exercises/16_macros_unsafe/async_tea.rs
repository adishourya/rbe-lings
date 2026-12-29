// GOAL
//   Ask for several prices at the same time, with async functions.
//
// DO
//   1. Write the async function `fetch_price(item)`: it takes a `String`, which can move into a
//      task, and gives back a `Result<i32, String>`. It first waits 50 ms, as if it asked a
//      server. "tea" is Ok(350) and "cake" Ok(405). For anything else it's an Err with "no " and
//      the item, like "no soup".
//   2. Write the async function `total(items)`: it takes a `&[&str]` and gives back a
//      `Result<i32, String>`. It asks for all prices at the same time, one task each with
//      `tokio::spawn`, and adds them up. If there are errors, it gives back the one of the first
//      item that has one.
//
// RULES
//   - Don't wait for one price before you ask for the next: the tests measure the time.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Ok(1105) true
//
// `rbe` also runs the tests at the bottom of this file.

use std::time::{Duration, Instant};
use tokio::time::sleep;

fn main() {
    let runtime = tokio::runtime::Runtime::new().unwrap(); // what #[tokio::main] does for you
    let start = Instant::now();
    let sum = runtime.block_on(total(&["tea", "cake", "tea"]));
    println!("{sum:?} {}", start.elapsed().as_millis() < 140);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let start = Instant::now();
        assert_eq!(runtime.block_on(total(&["tea"; 20])), Ok(7000));
        assert!(
            start.elapsed().as_millis() < 600,
            "one after the other? That takes 1000 ms"
        );
        assert_eq!(
            runtime.block_on(total(&["tea", "soup"])),
            Err(String::from("no soup"))
        );
    }
}
