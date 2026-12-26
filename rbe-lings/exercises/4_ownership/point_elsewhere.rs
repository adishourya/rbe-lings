// TODO: finish the two functions, and add one line in `main`.
// - `move_all` puts everything from one till into the other, so that `from` has 0 afterwards.
// - `change_order` replaces the whole text by "Water".
// - In `main`, `price` should point to `cake`. `tea` stays as it is.

fn move_all(from: &mut i32, to: &mut i32) {
    // from, to
}

fn change_order(order: &mut String) {
    // order
}

fn main() {
    let (mut front, mut back) = (1250, 300);
    move_all(&mut front, &mut back);
    println!("{front} {back}");

    let mut order = String::from("Tea");
    change_order(&mut order);
    println!("{order}");

    let (tea, cake) = (350, 405);
    let mut price = &tea;
    println!("{price}");
    // here
    println!("{price} {tea} {cake}");
}
