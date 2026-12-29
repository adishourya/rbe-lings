// GOAL
//   Give back `None` when there's no answer.
//
// DO
//   1. Repair `highest(amounts)`: Some with the highest amount, or None if the list is empty.
//   2. Write `divide(a, b)`: Some with `a / b` for two i32 (whole numbers, drop the rest), or None
//      if `b` is 0.
//   3. Write `price(name)`: it takes a `&str`. Some(350) for "tea", Some(405) for "cake", and None
//      for everything else.
//
// RULES
//   - `divide` and `price` give back an `Option<i32>`.
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   Some(9) None
//   Some(4) None
//   Some(350) None
//
// `rbe` also calls your functions with other values than `main` does.

fn highest(amounts: &[i32]) -> Option<i32> {
    let mut most = amounts[0];
    for cents in amounts {
        if *cents > most {
            most = *cents;
        }
    }
    most
}

fn main() {
    println!("{:?} {:?}", highest(&[3, 9, 4]), highest(&[]));
    println!("{:?} {:?}", divide(9, 2), divide(9, 0));
    println!("{:?} {:?}", price("tea"), price("soup"));
}
