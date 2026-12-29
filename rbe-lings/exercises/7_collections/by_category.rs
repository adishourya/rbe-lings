// GOAL
//   Add up expenses by category in a `HashMap`.
//
// DO
//   1. Finish `totals(expenses)`: from pairs like ("food", 350), give back a map with each
//      category and the sum of its cents.
//   2. Finish `most(totals)`: replace the TODO in the loop, so that `best` ends as the category
//      with the highest total. If two have the same total, take the one that comes first in the
//      alphabet. For an empty map, the result stays None.
//
// RULES
//   - Leave `main` and the first lines of the functions as they are.
//
// PRINTS, when it's right
//   Some(755) Some("food")
//
// `rbe` also calls your functions with other values than `main` does.

use std::collections::HashMap;

fn totals(expenses: &[(&str, i32)]) -> HashMap<String, i32> {
    HashMap::new()
}

fn most(totals: &HashMap<String, i32>) -> Option<String> {
    let mut best: Option<(&String, i32)> = None;
    for (name, cents) in totals {
        // TODO: `best` is None at first. When is this one better?
    }
    match best {
        Some((name, _)) => Some(name.clone()),
        None => None,
    }
}

fn main() {
    let t = totals(&[("food", 350), ("travel", 280), ("food", 405)]);
    println!("{:?} {:?}", t.get("food"), most(&t));
}
