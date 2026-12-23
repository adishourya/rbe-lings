fn main() {
    let price = 2550;
    let price = price as f64 / 100.0;
    {
        let price = 5;
        let price = price * 2;
        println!("Inside: {}", 10); // what is `price` here?
    }
    println!("Outside: {}", 25.5); // and here?
}
