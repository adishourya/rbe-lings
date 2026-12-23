use std::collections::BTreeMap;

// The expense report again, in chains. (A `BTreeMap` is a `HashMap` that keeps its keys sorted.)
//
// TODO:
// - `parse(text)`: all expenses, or a message with the number of the first bad line: "line 2: Cake"
// - `by_category(expenses)`: the total of each category
// - `top(expenses, n, wanted)`: the names of the n highest expenses among those the closure wants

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
