// GOAL
//   Keep a text for as long as it's needed. Here `order` is dropped too early.
//
// DO
//   1. Move one line to another place, so that `order` still exists where the last lines use it.
//
// RULES
//   - Move that line, and change no other. The inner braces stay.
//
// PRINTS, when it's right
//   Tea
//   Cake
//   8

fn main() {
    {
        let mut order = String::from("Tea");
        println!("{order}");
    }

    println!("Cake");
    order.push_str(" Cake");
    println!("{}", order.len());
}
