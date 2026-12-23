pub struct Expense {
    pub name: String,
    pub category: String,
    pub cents: i32,
}

pub fn parse(text: &str) -> (Vec<Expense>, i32) {
    let mut expenses = Vec::new();
    let mut unread = 0;
    for line in text.lines() {
        match parse_line(line) {
            Some(expense) => expenses.push(expense),
            None => unread += 1,
        }
    }
    (expenses, unread)
}

fn parse_line(line: &str) -> Option<Expense> {
    let Some((name, rest)) = line.split_once(",") else {
        return None;
    };
    let Some((category, cents)) = rest.split_once(",") else {
        return None;
    };
    let Some(cents) = to_number(cents) else {
        return None;
    };
    Some(Expense {
        name: String::from(name),
        category: String::from(category),
        cents,
    })
}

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
