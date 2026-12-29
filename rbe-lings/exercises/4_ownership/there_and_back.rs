// GOAL
//   Follow a text into a function and back out. That's two moves.
//
// DO
//   1. Finish `visit(order)`: return `order`, then the variable address of the parameter `order`,
//      then its data address. Both addresses as texts.
//   2. In `main`, replace each "?" by a comparison with `==` that answers the question in the
//      label. For the first two, compare `variable` with `variable_inside`, and `letters` with
//      `letters_inside`. (`letters` is the data address.)
//   3. For the last two you need the variable address and the data address of `back`. Get them in
//      the same way as those of `order` at the top of `main`.
//
// RULES
//   - The program has to find the answers: the words `true` and `false` may not be in your code.
//   - Leave the labels and the call of `visit` as they are.
//
// PRINTS, when it's right
//   order has the same variable address in main and in visit: false
//   order has the same data address in main and in visit: true
//   back has the same variable address as order in visit: false
//   back has the same data address as order at the start: true
//   Tea and cake
//
// `rbe` also calls your functions with other values than `main` does.

fn visit(order: String) -> (String, String, String) {
    (order, String::new(), String::new())
}

fn main() {
    let order = String::from("Tea and cake");
    let letters = format!("{:p}", order.as_ptr());
    let variable = format!("{:p}", &order);

    let (back, variable_inside, letters_inside) = visit(order);
    println!(
        "order has the same variable address in main and in visit: {}",
        "?"
    );
    println!(
        "order has the same data address in main and in visit: {}",
        "?"
    );
    println!(
        "back has the same variable address as order in visit: {}",
        "?"
    );
    println!(
        "back has the same data address as order at the start: {}",
        "?"
    );
    println!("{back}");
}
