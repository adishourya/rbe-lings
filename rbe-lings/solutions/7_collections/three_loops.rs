fn total(list: &[i32]) -> i32 {
    let mut sum = 0;
    for cents in list {
        sum += cents;
    }
    sum
}

fn raise(list: &mut Vec<i32>, percent: i32) {
    for cents in list {
        *cents += *cents * percent / 100;
    }
}

fn numbered(names: &[&str]) -> String {
    let mut text = String::new();
    for (i, name) in names.iter().enumerate() {
        text.push_str(&format!("{}. {name}\n", i + 1));
    }
    text
}

fn main() {
    let mut prices = vec![350, 400];
    println!("{}", total(&prices));
    raise(&mut prices, 10);
    println!("{prices:?}");
    print!("{}", numbered(&["tea", "cake"]));
}
