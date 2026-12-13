// Practises: `loop` with `break` and `continue`.
// RBE: Flow of Control → loop
//
// Add up 1, 2, 3, ... but skip every multiple of 3. Stop as soon as the total is greater than
// `limit`, and return the last number that was added.
// Example: limit = 10 adds 1, 2, (skips 3), 4, 5: the total is 12 > 10, so the answer is 5.

fn last_added(limit: u32) -> u32 {
    let mut n = 0;
    let mut total = 0;
    // TODO: write the `loop`. Use `continue` for the multiples of 3 and `break` to stop.
    n
}

fn main() {
    println!("{}", last_added(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_in_time() {
        assert_eq!(last_added(10), 5);
        assert_eq!(last_added(0), 1);
        assert_eq!(last_added(3), 4);
        assert_eq!(last_added(100), 17);
    }
}
