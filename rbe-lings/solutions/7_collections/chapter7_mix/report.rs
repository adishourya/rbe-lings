use crate::expense::{Expense, euros};
use std::collections::HashMap;

pub fn by_category(expenses: &[Expense]) -> String {
    let mut totals = HashMap::new();
    let mut names = Vec::new();
    for e in expenses {
        if !totals.contains_key(&e.category) {
            names.push(&e.category);
        }
        *totals.entry(&e.category).or_insert(0) += e.cents;
    }
    names.sort();

    let mut text = String::new();
    for name in names {
        if let Some(cents) = totals.get(name) {
            text.push_str(&format!("{name:<7}{:>6}\n", euros(*cents)));
        }
    }
    text
}
