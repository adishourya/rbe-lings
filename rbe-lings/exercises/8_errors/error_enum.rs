// A ticket machine.
//
// TODO: make the enum `TicketError` with `UnknownZone(i32)` and `TooLittle { missing: i32 }`. It
// needs Debug and PartialEq. Then finish the functions.
// - `price(zone)`: zone 1 costs 250, zone 2 costs 400. Other zones are an error.
// - `buy(zone, paid)`: gives back the change. Use `?`.
// - `message(error)`: "There is no zone 9" or "Please add 50 cents"

fn main() {
    println!("{:?}", buy(1, 300));
    if let Err(e) = buy(9, 300) {
        println!("{}", message(&e));
    }
    if let Err(e) = buy(2, 350) {
        println!("{}", message(&e));
    }
}
