// GOAL
//   Pass references on to other functions. At each call, ask: which type do I have, and which type
//   does the function want?
//
// DO
//   1. In `add_lunch`, repair the two calls of `add_price` by adding or removing a `&` or `&mut`.
//   2. In `main`, repair the two calls of `add_lunch` in the same way.
//   3. In `main`, one of the lines `*second += 60;` and `*first += 40;` uses a reference that has
//      moved. Change only the name in that line.
//
// RULES
//   - Keep all four calls, and leave the first lines of the functions (the parameters) as they
//     are.
//
// PRINTS, when it's right
//   Total: 2100

fn add_price(total: &mut i32, cents: &i32) {
    *total += *cents;
}

fn add_lunch(total: &mut i32, soup: &i32, drink: i32) {
    add_price(&mut total, &soup);
    add_price(&mut total, drink);
}

fn main() {
    let mut total = 0;
    let (soup, tea) = (650, 350);
    let price = &soup;
    let same = price;
    add_lunch(total, price, tea);
    add_lunch(total, same, tea);

    let first = &mut total;
    let second = first;
    *second += 60;
    *first += 40;
    println!("Total: {total}");
}
