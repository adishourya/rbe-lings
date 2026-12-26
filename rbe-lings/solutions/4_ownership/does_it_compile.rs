fn main() {
    // let other = order;
    // println!("{order}");
    println!("1: {}", false);

    // let look = &order;
    // let same = look;
    // println!("{look} {same}");
    println!("2: {}", true);

    // let change = &mut order;
    // let same = change;
    // change.push_str("!");
    // same.push_str("?");
    println!("3: {}", false);

    // let look = &order;
    // println!("{look}");
    // order.push_str("!");
    println!("4: {}", true);

    // let look = &order;
    // order.push_str("!");
    // println!("{look}");
    println!("5: {}", false);

    // let first = names.0;
    // println!("{first}");
    println!("6: {}", false);

    // let first = &names.0;
    // println!("{}", first.len());
    println!("7: {}", true);

    // let part = order[0..2];
    // println!("{part}");
    println!("8: {}", false);

    // let look = &order;
    // let other = order;
    // println!("{look} {other}");
    println!("9: {}", false);

    // let cents = &350;
    // println!("{}", *cents > 300);
    println!("10: {}", true);
}
