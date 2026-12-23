// The expense program keeps a text with all expenses, and a total.
//
// TODO: finish `add`. It should put a line like "Tea: 350\n" at the end of `log`, and add the
// cents to `total`. Then fix the two calls in `main`.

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
