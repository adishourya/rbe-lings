#[derive(Debug, Clone)]
struct Item {
    name: String,
    cents: i32,
}

fn main() {
    let tea = Item {
        name: String::from("Tea"),
        cents: 350,
    };
    let mut green = tea.clone();
    green.name = String::from("Green tea");

    println!("{:?}", tea);
    println!("{:?}", green);
    println!("same price: {}", tea.cents == green.cents);
}
