pub fn print_row(cents: i32) {
    println!("{:>5}.{:02}", cents / 100, cents % 100);
}
