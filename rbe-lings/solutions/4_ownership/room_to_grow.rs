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

    println!("Cake fits: {}", fits(&order, &cake));
    println!("Letters stayed: {}", add(&mut order, &cake));
    println!("Room: {}", order.capacity());

    println!("Jam fits: {}", fits(&order, &jam));
    add(&mut order, &jam); // whether they stay now depends on what's behind them
    println!("More room than before: {}", order.capacity() > 12);
    println!("{order}");
}
