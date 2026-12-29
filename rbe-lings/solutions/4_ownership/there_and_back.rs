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
        "The variable inside visit is in the same place as outside: {}",
        variable == variable_inside
    );
    println!(
        "The letters inside visit are in the same place as outside: {}",
        letters == letters_inside
    );
    println!(
        "The variable back is in the same place as the one inside visit: {}",
        variable_inside == format!("{:p}", &back)
    );
    println!(
        "The letters of back are in the same place as at the start: {}",
        letters == format!("{:p}", back.as_ptr())
    );
    println!("{back}");
}
