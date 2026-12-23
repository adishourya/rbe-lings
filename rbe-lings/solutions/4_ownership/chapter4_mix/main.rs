mod log;
mod money;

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
