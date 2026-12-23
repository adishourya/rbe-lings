fn add(log: &mut String, total: &mut i32, name: &String, cents: i32) {
    let line = format!("{name}: {cents}\n");
    log.push_str(&line);
    *total += cents;
}

fn main() {
    let mut log = String::new();
    let mut total = 0;
    let tea = String::from("Tea");
    let cake = String::from("Cake");

    add(&mut log, &mut total, &tea, 350);
    add(&mut log, &mut total, &cake, 405);

    print!("{log}");
    println!("Total: {total}");
}
