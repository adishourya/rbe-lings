fn main() {
    let mut order = String::from("tea");

    let look = &order;
    println!("First: {look}");

    order.push_str(", cake");
    order.push_str(", jam");

    println!("Now: {order}");
    println!("Length: {}", order.len());
}
