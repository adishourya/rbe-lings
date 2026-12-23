pub enum Category {
    Food,
    Travel(i32),
    Other(String),
}

pub struct Expense {
    pub name: String,
    cents: i32,
    category: Category,
}

impl Expense {
    pub fn new(name: &str, cents: i32, category: Category) -> Self {
        Self {
            name: String::from(name),
            cents,
            category,
        }
    }

    pub fn line(&self) -> String {
        let category = match &self.category {
            Category::Food => String::from("food"),
            Category::Travel(km) => format!("travel, {km} km"),
            Category::Other(note) => format!("other: {note}"),
        };
        format!(
            "{}: {}.{:02} ({category})",
            self.name,
            self.cents / 100,
            self.cents % 100
        )
    }

    pub fn over_budget(&self) -> bool {
        match &self.category {
            Category::Food => self.cents > 1000,
            Category::Travel(km) => self.cents > km * 20,
            Category::Other(_) => false,
        }
    }
}

pub fn first_over(expenses: &[Expense], limit: i32) -> Option<&Expense> {
    for e in expenses {
        if e.cents > limit {
            return Some(e);
        }
    }
    None
}
