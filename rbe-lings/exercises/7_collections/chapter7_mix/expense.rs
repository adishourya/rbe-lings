pub struct Expense {
    pub name: String,
    pub category: String,
    pub cents: i32,
}

// Step 1 in main.rs: `parse` goes here.

/// "350" gives Some(350). (How to turn text into a number is the next chapter.)
fn to_number(text: &str) -> Option<i32> {
    let mut n = 0;
    for c in text.chars() {
        let Some(digit) = c.to_digit(10) else {
            return None;
        };
        n = n * 10 + digit as i32;
    }
    Some(n)
}

pub fn euros(cents: i32) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}
