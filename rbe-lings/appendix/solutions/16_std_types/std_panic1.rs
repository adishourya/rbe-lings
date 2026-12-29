fn division(dividend: i32, divisor: i32) -> i32 {
    if divisor == 0 {
        panic!("division by zero");
    }
    dividend / divisor
}

fn average(xs: &[i32]) -> i32 {
    // A panic is for a bug in the caller; the message should say what they did wrong.
    if xs.is_empty() {
        panic!("average of an empty slice");
    }
    xs.iter().sum::<i32>() / xs.len() as i32
}

fn main() {
    println!("{}", division(7, 2));
    println!("{}", average(&[1, 2, 3, 6]));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    static DROPPED: AtomicBool = AtomicBool::new(false);

    // Records that it was dropped, like a heap allocation being freed.
    struct Guard;

    impl Drop for Guard {
        fn drop(&mut self) {
            DROPPED.store(true, Ordering::SeqCst);
        }
    }

    #[test]
    fn divides() {
        assert_eq!(division(7, 2), 3);
        assert_eq!(average(&[1, 2, 3, 6]), 3);
    }

    #[test]
    #[should_panic(expected = "division by zero")]
    fn divide_by_zero() {
        division(3, 0);
    }

    #[test]
    #[should_panic(expected = "average of an empty slice")]
    fn empty_average() {
        average(&[]);
    }

    #[test]
    fn unwinding_drops() {
        // `catch_unwind` stops the panic here so the test can look at what happened.
        let result = std::panic::catch_unwind(|| {
            let _guard = Guard;
            division(3, 0)
        });
        assert!(result.is_err());
        assert!(DROPPED.load(Ordering::SeqCst), "the guard was not dropped");
    }
}
