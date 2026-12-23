pub struct Expense {
    pub date: String,
    pub name: String,
    pub cents: i32,
}

impl Expense {
    pub fn new(date: &str, name: &str, cents: i32) -> Self {
        Self {
            date: String::from(date),
            name: String::from(name),
            cents,
        }
    }

    pub fn line(&self) -> String {
        format!("{} {:<8}{:>8}", self.date, self.name, euros(self.cents))
    }
}

pub fn euros(cents: i32) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}
