fn repay(debt: i32, monthly: i32) -> (i32, i32) {
    if monthly <= debt / 100 {
        return (0, 0);
    }
    let mut left = debt;
    let mut months = 0;
    let mut paid = 0;
    while left > 0 {
        left += left / 100;
        months += 1;
        let payment = if left < monthly { left } else { monthly };
        left -= payment;
        paid += payment;
    }
    (months, paid)
}

fn main() {
    let (months, paid) = repay(100000, 30000);
    println!("{months} months, {}.{:02} euro", paid / 100, paid % 100);
}
