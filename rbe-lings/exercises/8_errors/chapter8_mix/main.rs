// Reading expenses, with errors that tell where the problem is.
//
// TODO in expense.rs:
// - an enum `ParseError` for the three problems you see below
// - `total(text)`: adds up lines like "Tea,350". On a problem it gives back the number of the line
//   (from 1) and the ParseError, as a tuple.
// - `message(error)`: the texts below
// `main` is finished.
//
//     Total 7.55
//     line 2: no comma in "Cake 405"
//     line 3: "x" isn't an amount
//     line 1: -5 is below zero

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
