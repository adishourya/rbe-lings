use shop::money::euros;
use shop::total;

fn main() {
    println!("Tea and cake: {}", euros(total(&[350, 405])));
}
