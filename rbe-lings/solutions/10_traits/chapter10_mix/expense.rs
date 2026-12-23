use crate::money::Cents;
use std::fmt;
use std::str::FromStr;

pub enum Category {
    Food,
    Travel,
}

pub struct Expense {
    pub name: String,
    pub category: Category,
    pub cents: Cents,
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Category::Food => write!(f, "food"),
            Category::Travel => write!(f, "travel"),
        }
    }
}

impl FromStr for Category {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        match text {
            "food" => Ok(Category::Food),
            "travel" => Ok(Category::Travel),
            _ => Err(format!("{text}: unknown category")),
        }
    }
}

impl fmt::Display for Expense {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let what = format!("{} ({})", self.name, self.category);
        write!(f, "{what:<16}{:>8}", self.cents)
    }
}

impl FromStr for Expense {
    type Err = String;

    fn from_str(line: &str) -> Result<Self, String> {
        let mut parts = Vec::new();
        for p in line.split(',') {
            parts.push(p);
        }
        if parts.len() != 3 {
            return Err(format!("{line}: need name, category and cents"));
        }
        let Ok(cents) = parts[2].parse() else {
            return Err(format!("{}: not a number", parts[2]));
        };
        Ok(Expense {
            name: String::from(parts[0]),
            category: parts[1].parse()?,
            cents: Cents(cents),
        })
    }
}
