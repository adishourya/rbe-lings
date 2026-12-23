fn order(cups: i32, cakes: i32) -> String {
    let mut text = format!("{cups} x tea");
    if cakes > 0 {
        text = format!("{text}, {cakes} x cake");
    }
    text
}

fn stars(n: i32) -> String {
    let mut text = String::new(); // an empty one
    for _ in 0..n {
        text.push_str("*");
    }
    text
}

fn main() {
    println!("{}", order(2, 1));
    println!("{}", order(2, 0));
    println!("{}", stars(3));
}
