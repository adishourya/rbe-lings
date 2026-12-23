use crate::expense::{Expense, euros};

pub struct Log {
    text: String,
    total: i32,
    highest_name: String,
    highest_cents: i32,
}

impl Log {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            total: 0,
            highest_name: String::new(),
            highest_cents: 0,
        }
    }

    pub fn add(&mut self, expense: Expense) {
        self.text.push_str(&expense.line());
        self.text.push_str("\n");
        self.total += expense.cents;
        if expense.cents > self.highest_cents {
            self.highest_cents = expense.cents;
            self.highest_name = expense.name;
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn total(&self) -> String {
        format!("{:<19}{:>8}", "Total", euros(self.total))
    }

    pub fn highest(&self) -> &str {
        &self.highest_name
    }
}
