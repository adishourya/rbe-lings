use std::collections::HashMap;

fn totals(expenses: &[(&str, i32)]) -> HashMap<String, i32> {
    let mut totals = HashMap::new();
    for (category, cents) in expenses {
        *totals.entry(String::from(*category)).or_insert(0) += cents;
    }
    totals
}

fn most(totals: &HashMap<String, i32>) -> Option<String> {
    let mut best: Option<(&String, i32)> = None;
    for (name, cents) in totals {
        let better = match best {
            None => true,
            Some((best_name, most)) => *cents > most || (*cents == most && name < best_name),
        };
        if better {
            best = Some((name, *cents));
        }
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
