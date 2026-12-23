// TODO:
// - `total(list)` compiles, but `main` can't use the list after it. Let it borrow.
// - `raise(list, percent)` should raise every price in place.
// - `numbered(names)`: "1. tea\n2. cake\n"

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
