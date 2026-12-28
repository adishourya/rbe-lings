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
    println!("Inside, the same variable: {}", variable == variable_inside);
    println!("Inside, the same letters: {}", letters == letters_inside);
    println!(
        "Back again, the variable from inside: {}",
        variable_inside == format!("{:p}", &back)
    );
    println!(
        "Back again, the same letters: {}",
        letters == format!("{:p}", back.as_ptr())
    );
    println!("{back}");
}
