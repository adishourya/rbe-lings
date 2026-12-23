pub fn print(monthly_cents: i32) {
    let cents = monthly_cents * 12;
    println!("Year: {}.{:02}", cents / 100, cents % 100);
}
