fn main() {
    let mut order = String::from("Tea");
    {
        println!("{order}");
    }

    println!("Cake");
    order.push_str(" Cake");
    println!("{}", order.len());
}
