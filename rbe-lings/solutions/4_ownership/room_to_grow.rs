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

    println!("The cake fits into the capacity: {}", fits(&order, &cake));
    println!(
        "The data address stayed the same: {}",
        add(&mut order, &cake)
    );
    println!("Capacity: {}", order.capacity());

    println!("The jam fits into the capacity: {}", fits(&order, &jam));
    add(&mut order, &jam); // the data address can change here, or stay the same
    println!("The capacity has grown: {}", order.capacity() > 12);
    println!("{order}");
}
