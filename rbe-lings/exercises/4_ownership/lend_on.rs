// TODO: make it compile. For each call, ask: what do I have, and what does the function want?
// In `main`, one of the last lines uses something that has moved. Repair that line. In the end the
// total should be 2100.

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
