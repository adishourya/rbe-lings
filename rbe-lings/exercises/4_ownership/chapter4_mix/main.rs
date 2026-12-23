// The expense program, with what you know now. `main` is finished: read it first. It tells you what
// each function needs. Should it look, change, or take?
//
// TODO: write the functions in money.rs and log.rs, and add what's missing at the top of this file.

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
