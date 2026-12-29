// GOAL
//   Answer three questions about what was spent in a week. `week` has 7 amounts in cents, from
//   Monday to Sunday.
//
// DO
//   1. Finish `total(week)`: give back the sum of all seven amounts.
//   2. Finish `most(week)`: give back the highest amount and its position, as a tuple. Monday is
//      position 0. If two days have the same amount, the first one counts.
//   3. Write `days_over(week, limit)`: give back, as an i32, on how many days it was more than
//      `limit`. Exactly `limit` doesn't count.
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   [350, 0, 1200, 480, 2350, 999, 0]
//   total 5379
//   most, and the day: (2350, 4)
//   days over 500: 3
//
// `rbe` also calls your functions with other values than `main` does.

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
