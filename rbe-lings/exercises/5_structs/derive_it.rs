// TODO: two things are missing above the struct, and one line in `main` gives the tea away. Don't
// change the `println!` lines.

struct Item {
    name: String,
    cents: i32,
}

fn main() {
    let tea = Item {
        name: String::from("Tea"),
        cents: 350,
    };
    let mut green = tea;
    green.name = String::from("Green tea");

    println!("{:?}", tea);
    println!("{:?}", green);
    println!("same price: {}", tea.cents == green.cents);
}
