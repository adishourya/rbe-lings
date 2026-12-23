// TODO: work out by hand what `price` is in both places, and replace the blanks with that number.

fn main() {
    let price = 2550;
    let price = price as f64 / 100.0;
    {
        let price = 5;
        let price = price * 2;
        println!("Inside: {}", __); // what is `price` here?
    }
    println!("Outside: {}", __); // and here?
}
