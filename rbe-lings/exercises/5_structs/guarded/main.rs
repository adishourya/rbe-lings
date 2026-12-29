// GOAL
//   Make a type that can't hold an impossible value: nothing is colder than -273.15 degrees
//   Celsius. There are two files: main.rs (this one) and temperature.rs. `o` shows the other one.
//
// DO
//   1. In temperature.rs, make a public struct `Temperature` with one private field, an f64.
//   2. Write `Temperature::new(degrees)`: below `COLDEST`, it makes one with `COLDEST` instead.
//   3. Write the method `set(degrees)`: it changes the temperature. Below `COLDEST`, it changes
//      nothing.
//   4. Write the method `celsius()`: it gives back the degrees, an f64.
//   5. Here, above `main`, announce the module and bring in the type with `use`.
//
// RULES
//   - Leave `main` itself as it is.
//
// PRINTS, when it's right
//   21.5
//   21.5
//   -273.15

fn main() {
    let mut room = Temperature::new(21.5);
    println!("{}", room.celsius());

    room.set(-500.0); // impossible, so nothing changes
    println!("{}", room.celsius());

    let space = Temperature::new(-1000.0); // the coldest there is, instead
    println!("{}", space.celsius());
}
