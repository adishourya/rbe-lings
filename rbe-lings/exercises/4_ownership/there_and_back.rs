// GOAL
//   Follow a text into a function and back out. That's two moves.
//
// DO
//   1. Finish `visit(order)`: give back the order, then the address of the variable `order` inside
//      the function, then the address of its first letter. Both addresses as texts.
//   2. In `main`, replace each "?" by a comparison with `==` that answers the question in the
//      label. For the first two, compare `variable_inside` with `variable`, and `letters_inside`
//      with `letters`.
//   3. For the last two, you need the addresses of `back` and of its first letter. Get them in the
//      same way as at the top of `main`.
//
// RULES
//   - The program has to find the answers: the words `true` and `false` may not be in your code.
//   - Leave the labels and the call of `visit` as they are.
//
// PRINTS, when it's right
//   The variable inside visit is in the same place as outside: false
//   The letters inside visit are in the same place as outside: true
//   The variable back is in the same place as the one inside visit: false
//   The letters of back are in the same place as at the start: true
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
        "The variable inside visit is in the same place as outside: {}",
        "?"
    );
    println!(
        "The letters inside visit are in the same place as outside: {}",
        "?"
    );
    println!(
        "The variable back is in the same place as the one inside visit: {}",
        "?"
    );
    println!(
        "The letters of back are in the same place as at the start: {}",
        "?"
    );
    println!("{back}");
}
