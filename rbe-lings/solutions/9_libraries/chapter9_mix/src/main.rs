use expenses::parse::parse;
use expenses::total;

fn main() {
    let text = "Tea,350\nCake,405";
    match parse(text) {
        Ok(all) => {
            let sum = total(&all);
            println!("{} expenses, {}.{:02}", all.len(), sum / 100, sum % 100);
        }
        Err(e) => println!("Error: {e}"),
    }
}
