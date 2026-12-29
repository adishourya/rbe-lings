// GOAL
//   "The same" can mean two things: two texts with the same letters, or one and the same String.
//   Write a function for each.
//
// DO
//   1. Finish `equal(a, b)`: return true if both texts have the same letters.
//   2. Finish `same(a, b)`: return true if `a` and `b` have the same data address, so that both
//      point to one and the same String. (`std::ptr::eq` compares the data addresses of two
//      references.)
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   mine and yours: equal true, same false
//   mine and look: equal true, same true
//
// `rbe` also calls your functions with other values than `main` does.

fn equal(a: &String, b: &String) -> bool {
    false
}

fn same(a: &String, b: &String) -> bool {
    false
}

fn main() {
    let mine = String::from("tea");
    let yours = String::from("tea");
    let look = &mine;
    println!(
        "mine and yours: equal {}, same {}",
        equal(&mine, &yours),
        same(&mine, &yours)
    );
    println!(
        "mine and look: equal {}, same {}",
        equal(&mine, look),
        same(&mine, look)
    );
}
