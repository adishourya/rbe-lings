fn fits(text: &String, more: &String) -> bool {
    text.len() + more.len() <= text.capacity()
}

fn add(text: &mut String, more: &String) -> bool {
    let before = format!("{:p}", text.as_ptr());
    text.push_str(more);
    before == format!("{:p}", text.as_ptr())
}

fn main() {
    let (cake, jam) = (String::from(" and cake"), String::from(" and jam"));
    let mut order = String::with_capacity(12);
    order.push_str("Tea");

    println!("There is room for the cake: {}", fits(&order, &cake));
    println!("The letters stayed in place: {}", add(&mut order, &cake));
    println!("Room for letters in all: {}", order.capacity());

    println!("There is room for the jam: {}", fits(&order, &jam));
    add(&mut order, &jam); // whether they stay now depends on what's behind them
    println!("There is more room than before: {}", order.capacity() > 12);
    println!("{order}");
}
