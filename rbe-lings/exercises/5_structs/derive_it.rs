// GOAL
//   Make a struct that can be printed with `{:?}` and copied with `clone`.
//
// DO
//   1. Above `struct Item`, add a `derive` line with the two traits it needs for that.
//   2. In `main`, repair the line `let mut green = tea;`, so that `tea` can still be used
//      afterwards.
//
// RULES
//   - Leave the `println!` lines and the fields as they are.
//
// PRINTS, when it's right
//   Item { name: "Tea", cents: 350 }
//   Item { name: "Green tea", cents: 350 }
//   same price: true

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
