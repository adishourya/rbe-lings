fn move_all(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

fn change_order(order: &mut String) {
    *order = String::from("Water");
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
    price = &cake;
    println!("{price} {tea} {cake}");
}
