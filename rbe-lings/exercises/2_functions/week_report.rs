// What we spent, from Monday to Sunday, in cents.
//
// TODO: finish the functions. All of them take an array of 7 numbers.
// - `total(week)`: everything together
// - `most(week)`: the highest amount, and on which day (0 is Monday), as a tuple
// - `days_over(week, limit)`: on how many days was it more than `limit`?

fn total(week: [i32; 7]) -> i32 {
    0
}

fn most(week: [i32; 7]) -> (i32, usize) {
    let mut highest = week[0];
    let mut on_day = 0;
    // `0..7` works too, but this stays right if the length ever changes.
    for day in 0..week.len() {
        // TODO
    }
    (highest, on_day)
}

fn main() {
    let week = [350, 0, 1200, 480, 2350, 999, 0];
    println!("{:?}", week);
    println!("total {}", total(week));
    println!("most, and the day: {:?}", most(week));
    println!("days over 500: {}", days_over(week, 500));
}
