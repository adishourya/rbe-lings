// Nothing is colder than -273.15 degrees Celsius. This type should make sure of it.
//
// TODO: write the type in temperature.rs. `main` stays as it is, apart from what's missing at the
// top.

fn main() {
    let mut room = Temperature::new(21.5);
    println!("{}", room.celsius());

    room.set(-500.0); // impossible, so nothing changes
    println!("{}", room.celsius());

    let space = Temperature::new(-1000.0); // the coldest there is, instead
    println!("{}", space.celsius());
}
