// GOAL
//   Let a function change a text and a number that belong to somebody else.
//
// DO
//   1. Finish `add`: put `line` at the end of `log`, and add `cents` to `total`.
//   2. Repair the two calls of `add` in `main`, so that it can change `log` and `total`.
//
// RULES
//   - Leave the first line of `add` (the parameters) and the `println!` and `print!` lines as they
//     are.
//
// PRINTS, when it's right
//   Tea: 350
//   Cake: 405
//   Total: 755
//
// `rbe` also calls your functions with other values than `main` does.

fn add(log: &mut String, total: &mut i32, name: &String, cents: i32) {
    let line = format!("{name}: {cents}\n");
}

fn main() {
    let mut log = String::new();
    let mut total = 0;
    let tea = String::from("Tea");
    let cake = String::from("Cake");

    add(log, total, &tea, 350);
    add(log, total, &cake, 405);

    print!("{log}");
    println!("Total: {total}");
}
