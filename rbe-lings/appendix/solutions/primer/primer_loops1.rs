fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

fn numbered(items: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, item) in items.iter().enumerate() {
        out.push(format!("{i}: {item}"));
    }
    out
}

fn halvings(mut n: u32) -> u32 {
    let mut count = 0;
    while n > 0 {
        n /= 2;
        count += 1;
    }
    count
}

fn first_power_over(base: u64, limit: u64) -> u64 {
    let mut x = 1;
    loop {
        x *= base;
        if x > limit {
            break x;
        }
    }
}

fn main() {
    println!("{}", sum_to(10));
    println!("{:?}", numbered(&["tea", "toast"]));
    println!("{}", halvings(8));
    println!("{}", first_power_over(3, 100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(sum_to(10), 55);
        assert_eq!(sum_to(0), 0);
    }

    #[test]
    fn numbers_items() {
        assert_eq!(numbered(&["tea", "toast"]), vec!["0: tea", "1: toast"]);
        assert!(numbered(&[]).is_empty());
    }

    #[test]
    fn counts_halvings() {
        assert_eq!(halvings(8), 4);
        assert_eq!(halvings(1), 1);
        assert_eq!(halvings(0), 0);
    }

    #[test]
    fn finds_power() {
        assert_eq!(first_power_over(3, 100), 243);
        assert_eq!(first_power_over(2, 1), 2);
    }
}
