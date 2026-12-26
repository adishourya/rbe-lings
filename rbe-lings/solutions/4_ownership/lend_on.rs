fn add_price(total: &mut i32, cents: &i32) {
    *total += *cents;
}

fn add_lunch(total: &mut i32, soup: &i32, drink: i32) {
    add_price(total, soup);
    add_price(total, &drink);
}

fn main() {
    let mut total = 0;
    let (soup, tea) = (650, 350);
    let price = &soup;
    let same = price;
    add_lunch(&mut total, price, tea);
    add_lunch(&mut total, same, tea);

    let first = &mut total;
    let second = first;
    *second += 60;
    *second += 40;
    println!("Total: {total}");
}
