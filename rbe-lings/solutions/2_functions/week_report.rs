fn total(week: [i32; 7]) -> i32 {
    let mut sum = 0;
    for cents in week {
        sum += cents;
    }
    sum
}

fn most(week: [i32; 7]) -> (i32, usize) {
    let mut highest = week[0];
    let mut on_day = 0;
    // `0..7` works too, but this stays right if the length ever changes.
    for day in 0..week.len() {
        if week[day] > highest {
            highest = week[day];
            on_day = day;
        }
    }
    (highest, on_day)
}

fn days_over(week: [i32; 7], limit: i32) -> i32 {
    let mut days = 0;
    for cents in week {
        if cents > limit {
            days += 1;
        }
    }
    days
}

fn main() {
    let week = [350, 0, 1200, 480, 2350, 999, 0];
    println!("{:?}", week);
    println!("total {}", total(week));
    println!("most, and the day: {:?}", most(week));
    println!("days over 500: {}", days_over(week, 500));
}
