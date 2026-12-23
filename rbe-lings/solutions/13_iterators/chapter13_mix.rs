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

fn parse(text: &str) -> Result<Vec<Expense>, String> {
    text.lines()
        .enumerate()
        .map(|(i, line)| parse_line(line).ok_or(format!("line {}: {line}", i + 1)))
        .collect()
}

fn by_category(expenses: &[Expense]) -> BTreeMap<&str, i32> {
    expenses.iter().fold(BTreeMap::new(), |mut totals, e| {
        *totals.entry(e.category.as_str()).or_insert(0) += e.cents;
        totals
    })
}

fn top(expenses: &[Expense], n: usize, wanted: impl Fn(&Expense) -> bool) -> Vec<&str> {
    let mut chosen: Vec<&Expense> = expenses.iter().filter(|e| wanted(e)).collect();
    chosen.sort_by_key(|e| -e.cents);
    chosen.iter().take(n).map(|e| e.name.as_str()).collect()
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
