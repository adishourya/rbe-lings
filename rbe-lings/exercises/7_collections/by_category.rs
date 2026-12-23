use std::collections::HashMap;

// TODO:
// - `totals(expenses)`: from pairs like ("food", 350), what was spent in each category
// - `most(totals)`: the category with the highest total, or None if there's nothing. If two are the
//   same, take the one that comes first in the alphabet. (Texts can be compared with <.)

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
