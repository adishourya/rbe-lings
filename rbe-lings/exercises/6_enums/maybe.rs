// TODO: finish the three functions. Each gives back an Option<i32>.
// - `highest(amounts)`: None if the slice is empty (`amounts.is_empty()`)
// - `divide(a, b)`: None if b is 0
// - `price(name)`: "tea" costs 350, "cake" 405, and we don't have anything else.
//   (`match` works for texts too, with `_ =>` for all the rest.)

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
