// GOAL
//   Go through a list in three ways: to look, to change, and with numbers.
//
// DO
//   1. Repair `total(list)`, so that it borrows the list instead of taking it.
//   2. Finish `raise(list, percent)`: make every price in the list higher by `percent` percent
//      (whole cents, drop the rest).
//   3. Write `numbered(names)`: it takes a `&[&str]` and gives back a String with one line for
//      each name, numbered from 1. For tea and cake, that's "1. tea\n2. cake\n".
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   750
//   [385, 440]
//   1. tea
//   2. cake
//
// `rbe` also calls your functions with other values than `main` does.

fn total(list: Vec<i32>) -> i32 {
    let mut sum = 0;
    for cents in list {
        sum += cents;
    }
    sum
}

fn raise(list: &mut Vec<i32>, percent: i32) {
    for cents in list {
        // TODO
    }
}

fn main() {
    let mut prices = vec![350, 400];
    println!("{}", total(&prices));
    raise(&mut prices, 10);
    println!("{prices:?}");
    print!("{}", numbered(&["tea", "cake"]));
}
