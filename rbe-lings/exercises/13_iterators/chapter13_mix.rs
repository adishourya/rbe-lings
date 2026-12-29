// GOAL
//   Write the expense report again, in chains.
//
// DO
//   1. Write `parse(text)`: it gives back a `Result` with a `Vec<Expense>` for all lines. If
//      `parse_line` gives None for a line, it's an Err with a String for the first such line, like
//      "line 2: Cake". Lines are counted from 1.
//   2. Write `by_category(expenses)`: it takes a `&[Expense]` and gives back a `BTreeMap` with the
//      total of each category. (That's a `HashMap` that keeps its keys sorted.) The keys are
//      `&str`.
//   3. Write `top(expenses, n, wanted)`: among the expenses for which the closure `wanted` says
//      true, take the `n` highest, and give back their names in a `Vec`, the highest first. If
//      there are fewer than `n`, it gives back all of them.
//
// RULES
//   - Use chains instead of `for` and `while` loops.
//   - Leave `Expense`, `parse_line`, `main` and the tests as they are.
//
// PRINTS, when it's right
//   {"food": 755, "travel": 280}
//   ["Cake"]
//   Err("line 2: Cake")
//
// `rbe` also runs the tests at the bottom of this file.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
struct Expense {
    name: String,
    category: String,
    cents: i32,
}

fn parse_line(line: &str) -> Option<Expense> {
    let (name, rest) = line.split_once(',')?;
    let (category, cents) = rest.split_once(',')?;
    let cents = cents.parse().ok()?;
    Some(Expense {
        name: name.to_string(),
        category: category.to_string(),
        cents,
    })
}

fn main() {
    let all = parse("Tea,food,350\nBus,travel,280\nCake,food,405").unwrap();
    println!("{:?}", by_category(&all));
    println!("{:?}", top(&all, 1, |e| e.category == "food"));
    println!("{:?}", parse("Tea,food,350\nCake"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let all = parse("Tea,food,350\nBus,travel,280\nCake,food,405").unwrap();
        assert_eq!(all.len(), 3);
        let totals: Vec<(&str, i32)> = by_category(&all).into_iter().collect();
        assert_eq!(totals, vec![("food", 755), ("travel", 280)]);
        assert_eq!(top(&all, 2, |_| true), vec!["Cake", "Tea"]);
        assert_eq!(top(&all, 5, |e| e.category == "travel"), vec!["Bus"]);
        assert_eq!(
            parse("Tea,food,350\nCake\nx"),
            Err(String::from("line 2: Cake"))
        );
    }
}
