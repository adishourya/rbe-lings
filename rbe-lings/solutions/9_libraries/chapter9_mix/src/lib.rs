//! Reads expenses from text and adds them up.

pub mod parse;

use parse::Expense;

/// Everything together, in cents.
///
/// ```
/// let all = expenses::parse::parse("Tea,350\nCake,405").unwrap();
/// assert_eq!(expenses::total(&all), 755);
/// ```
pub fn total(expenses: &[Expense]) -> i32 {
    let mut sum = 0;
    for e in expenses {
        sum += e.cents;
    }
    sum
}
