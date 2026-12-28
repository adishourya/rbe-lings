// "Tea and Tea"
fn twice() -> String {
    let order = String::from("Tea");
    let other = &order;
    format!("{order} and {other}")
}

// "Tea!?"
fn two_changes() -> String {
    let mut order = String::from("Tea");
    let change = &mut order;
    change.push_str("!");
    let same = change;
    same.push_str("?");
    order
}

// "3 12": the lengths before and after
fn before_and_after() -> String {
    let mut order = String::from("Tea");
    let before = order.len();
    order.push_str(" and cake");
    format!("{} {}", before, order.len())
}

// The length of the first name
fn first_length(names: &(String, String)) -> usize {
    let first = &names.0;
    first.len()
}

// "Te"
fn first_two() -> String {
    let order = String::from("Tea");
    let part = &order[0..2];
    format!("{part}")
}

// "Tea, still Tea"
fn new_owner() -> String {
    let order = String::from("Tea");
    let other = order;
    let look = &other;
    format!("{look}, still {other}")
}

fn main() {
    println!("{} / {} / {}", twice(), two_changes(), before_and_after());
    let names = (String::from("Ann"), String::from("Ben"));
    println!(
        "{} / {} / {}",
        first_length(&names),
        first_two(),
        new_owner()
    );
}
