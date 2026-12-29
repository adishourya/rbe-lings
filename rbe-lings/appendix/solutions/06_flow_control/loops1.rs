fn last_added(limit: u32) -> u32 {
    let mut n = 0;
    let mut total = 0;
    loop {
        n += 1;
        // `continue` jumps straight to the next iteration, so the skipped number is never added.
        if n % 3 == 0 {
            continue;
        }
        total += n;
        if total > limit {
            break;
        }
    }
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
