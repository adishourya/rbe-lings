fn visit(order: String) -> (String, String, String) {
    let variable = format!("{:p}", &order);
    let letters = format!("{:p}", order.as_ptr());
    (order, variable, letters)
}

fn main() {
    let order = String::from("Tea and cake");
    let letters = format!("{:p}", order.as_ptr());
    let variable = format!("{:p}", &order);

    let (back, variable_inside, letters_inside) = visit(order);
    println!(
        "order has the same variable address in main and in visit: {}",
        variable == variable_inside
    );
    println!(
        "order has the same data address in main and in visit: {}",
        letters == letters_inside
    );
    println!(
        "back has the same variable address as order in visit: {}",
        variable_inside == format!("{:p}", &back)
    );
    println!(
        "back has the same data address as order at the start: {}",
        letters == format!("{:p}", back.as_ptr())
    );
    println!("{back}");
}
