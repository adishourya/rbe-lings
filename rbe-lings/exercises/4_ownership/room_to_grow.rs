// GOAL
//   Find out when a text has to move on the heap because it grows.
//
// DO
//   1. Finish `fits(text, more)`: return whether the letters of `more` fit into the capacity of
//      `text`, after the letters it already has. If they fit exactly, that counts, too.
//   2. Finish `add(text, more)`: add `more` to the end of `text`, and return whether the data
//      address of `text` is still the same. So keep the data address (`as_ptr()`) before you add.
//
// RULES
//   - Compare to get the answers: the words `true` and `false` may not be in your code.
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   The cake fits into the capacity: true
//   The data address stayed the same: true
//   Capacity: 12
//   The jam fits into the capacity: false
//   The capacity has grown: true
//   Tea and cake and jam
//
// `rbe` also calls your functions with other values than `main` does.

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

    println!("The cake fits into the capacity: {}", fits(&order, &cake));
    println!(
        "The data address stayed the same: {}",
        add(&mut order, &cake)
    );
    println!("Capacity: {}", order.capacity());

    println!("The jam fits into the capacity: {}", fits(&order, &jam));
    add(&mut order, &jam); // the data address can change here, or stay the same
    println!("The capacity has grown: {}", order.capacity() > 12);
    println!("{order}");
}
