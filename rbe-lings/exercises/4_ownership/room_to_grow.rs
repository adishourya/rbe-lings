// Does the text have to look for a new place when it grows?
//
// TODO:
// - `fits(text, more)`: is there enough room for `more` behind the letters of `text`?
// - `add(text, more)`: puts `more` at the end. It gives back whether the letters are still in the
//   same place, so write down their address first.

fn fits(text: &String, more: &String) -> bool {
    false
}

fn add(text: &mut String, more: &String) -> bool {
    false
}

fn main() {
    let (cake, jam) = (String::from(" and cake"), String::from(" and jam"));
    let mut order = String::with_capacity(12);
    order.push_str("Tea");

    println!("Cake fits: {}", fits(&order, &cake));
    println!("Letters stayed: {}", add(&mut order, &cake));
    println!("Room: {}", order.capacity());

    println!("Jam fits: {}", fits(&order, &jam));
    add(&mut order, &jam); // whether they stay now depends on what's behind them
    println!("More room than before: {}", order.capacity() > 12);
    println!("{order}");
}
