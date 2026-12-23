mod temperature;

use temperature::Temperature;

fn main() {
    let mut room = Temperature::new(21.5);
    println!("{}", room.celsius());

    room.set(-500.0); // impossible, so nothing changes
    println!("{}", room.celsius());

    let space = Temperature::new(-1000.0); // the coldest there is, instead
    println!("{}", space.celsius());
}
