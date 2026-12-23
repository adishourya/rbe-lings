pub fn format_line(cents: i32) {
    println!("{}.{:02}", cents / 100, cents % 100);
}
