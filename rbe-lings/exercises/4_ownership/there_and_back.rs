// A text goes into a function and comes back out. Follow it: that's two moves.
//
// TODO:
// - `visit(order)` gives back three things: the order itself, and from *inside* the function the
//   address of its variable and of its first letter.
// - In `main`, compare. Let the program find out: don't write true or false yourself.

fn visit(order: String) -> (String, String, String) {
    (order, String::new(), String::new())
}

fn main() {
    let order = String::from("Tea and cake");
    let letters = format!("{:p}", order.as_ptr());
    let variable = format!("{:p}", &order);

    let (back, variable_inside, letters_inside) = visit(order);
    println!("Inside, the same variable: {}", "?");
    println!("Inside, the same letters: {}", "?");
    println!("Back again, the variable from inside: {}", "?");
    println!("Back again, the same letters: {}", "?");
    println!("{back}");
}
