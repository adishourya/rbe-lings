// Nothing to change here.

pub fn euros(cents: i32) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}
