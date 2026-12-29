// GOAL
//   Go on with the expense program. There are three files: main.rs (this one), money.rs and
//   log.rs. `o` goes through them.
//
// DO
//   1. Here, above `main`, declare the modules `money` and `log`.
//   2. In money.rs, write `euros(cents)`: it takes an amount in cents, an i32, and
//      returns it as a text like "3.50".
//   3. In log.rs, write `add(text, total, date, name, cents)`. It adds one line to the end of
//      `text`, and adds `cents` to `total`. The line is the date, a space, the name 6 wide on the
//      left, and the amount 8 wide on the right.
//   4. In log.rs, write `is_december(date)`: it returns whether the month of a date like
//      "2026-12-24" is December.
//
// RULES
//   - Leave `main` itself as it is. From the calls you can see what each function borrows, and
//     what it changes.
//   - In log.rs, get to money.rs with a path or `use` that begins with `crate::money`.
//   - Don't use `clone`, and don't write the total (3345, 33.45) yourself.
//
// PRINTS, when it's right
//   2026-12-01 Tea       3.50
//   2026-12-24 Tree     29.95
//   Total     33.45
//   In December: 33.45

fn main() {
    let mut text = String::new();
    let mut total = 0;

    log::add(&mut text, &mut total, "2026-12-01", "Tea", 350);
    log::add(&mut text, &mut total, "2026-12-24", "Tree", 2995);

    print!("{text}");
    println!("Total     {}", money::euros(total));

    if log::is_december("2026-12-24") {
        println!("In December: {}", money::euros(total));
    }
}
