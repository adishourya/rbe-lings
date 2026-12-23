/// How much is taken off.
fn discount(cents: i32) -> i32 {
    if cents >= 20000 {
        2000
    } else if cents >= 10000 {
        cents / 10
    } else if cents >= 5000 {
        cents / 20
    } else {
        0
    }
}

fn main() {
    println!("{} {} {}", discount(4999), discount(5000), discount(12000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_orders_get_nothing() {
        assert_eq!(discount(4999), 0);
    }

    #[test]
    fn exactly_at_the_limits() {
        assert_eq!(discount(5000), 250);
        assert_eq!(discount(10000), 1000);
    }

    #[test]
    fn never_more_than_2000() {
        assert_eq!(discount(20000), 2000);
        assert_eq!(discount(500000), 2000);
    }
}
