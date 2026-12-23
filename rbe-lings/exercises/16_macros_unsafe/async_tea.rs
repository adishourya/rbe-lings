use std::time::{Duration, Instant};
use tokio::time::sleep;

// TODO:
// - `fetch_price(item)`: async. Waits 50 ms, as if it asked a server. "tea" is Ok(350), "cake"
//   Ok(405), anything else an Err with "no soup", for example.
// - `total(items)`: asks for all prices *at the same time*, with `tokio::spawn`, and adds them up.
//   The first error wins. (Awaiting what `spawn` gives you is a Result, as with `join`.)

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
