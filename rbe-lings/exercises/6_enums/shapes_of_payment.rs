// What a delivery costs depends on how it's sent.
//
// TODO: make the enum `Delivery`:
// - `Pickup`: free
// - `Bike(i32)`: with the distance in km. 100 cents a km, but at least 300.
// - `Parcel { grams: i32, express: bool }`: 500 up to 2000 grams, 900 above, and 700 more if
//   express
// Then write the method `cents(&self)`.

fn main() {
    println!("{}", Delivery::Pickup.cents());
    println!("{}", Delivery::Bike(5).cents());
    println!(
        "{}",
        Delivery::Parcel {
            grams: 2500,
            express: true
        }
        .cents()
    );
}
