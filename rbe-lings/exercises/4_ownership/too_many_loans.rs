// TODO: make it compile without `clone`. Every `println!` stays, and the output should be:
//
//     First: tea
//     Now: tea, cake, jam
//     Length: 14
//
// You may change the order of the lines, and leave out loans that aren't needed.

fn main() {
    let mut order = String::from("tea");

    let look = &order;
    let one = &mut order;
    let two = &mut order;

    one.push_str(", cake");
    two.push_str(", jam");

    println!("First: {look}");
    println!("Now: {order}");
    println!("Length: {}", order.len());
}
