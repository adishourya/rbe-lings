// TODO: make an enum `Size` with Small, Medium and Large. Then finish `cents(size)`: 250, 300 and
// 350, and `bigger(size)`, which gives the next size up. Large stays Large.

fn main() {
    println!("{}", cents(Size::Medium));
    println!("{}", cents(bigger(Size::Medium)));
    println!("{}", cents(bigger(Size::Large)));
}
