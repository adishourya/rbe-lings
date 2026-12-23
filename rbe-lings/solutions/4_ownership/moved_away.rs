fn main() {
    let mut ann = String::from("tea");
    let ben = ann.clone();
    println!("Ann ordered {ann}");
    println!("Ben ordered {ben}");

    ann.push_str(" and cake");
    println!("Then Ann added cake: {ann}");
    println!("Ben still has: {ben}");

    let cups = 2;
    let same_cups = cups;
    println!("{cups} cups");
}
