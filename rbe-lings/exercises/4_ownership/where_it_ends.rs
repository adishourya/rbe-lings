// `order` ends too early.
// TODO: make it compile by moving one line. It should print Tea, Cake, and 8: how many letters both
// have, plus the space.

fn main() {
    {
        let mut order = String::from("Tea");
        println!("{order}");
    }

    println!("Cake");
    order.push_str(" Cake");
    println!("{}", order.len());
}
