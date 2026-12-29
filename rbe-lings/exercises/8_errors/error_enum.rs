// GOAL
//   Make a type for the errors of a ticket machine.
//
// DO
//   1. Make the enum `TicketError` with `UnknownZone(i32)` and `TooLittle { missing: i32 }`, and
//      derive Debug and PartialEq for it.
//   2. Write `price(zone)`: it takes an i32 and gives back a `Result<i32, TicketError>`. Zone 1
//      costs 250, and zone 2 costs 400. Any other zone gives UnknownZone with that number.
//   3. Write `buy(zone, paid)`: it gives back Ok with the change (what's left of `paid`). If it's
//      too little, it gives TooLittle with the cents that are missing. Get the price with
//      `price(zone)?`.
//   4. Write `message(error)`: it takes a `&TicketError` and gives back a String like "There is no
//      zone 9" or "Please add 50 cents".
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   Ok(50)
//   There is no zone 9
//   Please add 50 cents
//
// `rbe` also calls your functions with other values than `main` does.

fn main() {
    println!("{:?}", buy(1, 300));
    if let Err(e) = buy(9, 300) {
        println!("{}", message(&e));
    }
    if let Err(e) = buy(2, 350) {
        println!("{}", message(&e));
    }
}
