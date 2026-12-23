mod expense;

fn main() {
    for text in [
        "Tea,350\nCake,405",
        "Tea,350\nCake 405",
        "a,1\nb,2\nc,x",
        "Tea,-5",
    ] {
        match expense::total(text) {
            Ok(cents) => println!("Total {}.{:02}", cents / 100, cents % 100),
            Err((line, error)) => println!("line {line}: {}", expense::message(&error)),
        }
    }
}
