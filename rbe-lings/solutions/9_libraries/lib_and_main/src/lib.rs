pub mod money;

pub fn total(prices: &[i32]) -> i32 {
    let mut sum = 0;
    for cents in prices {
        sum += cents;
    }
    sum
}
