// Steps 1 to 3 in main.rs: the struct `Expense` goes here. `euros` is finished.

pub fn euros(cents: i32) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}
