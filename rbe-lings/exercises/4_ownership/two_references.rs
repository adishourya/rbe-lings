// `let s = r;` copies a reference. Prove what's copied, and what isn't.
//
// TODO: replace each "?" by a comparison of two addresses. `format!("{:p}", r)` is the address that's
// *in* `r`. `format!("{:p}", &r)` is the place *of* `r`. Don't write true or false yourself.

fn main() {
    let order = String::from("Tea");
    let r = &order;
    let s = r;
    println!("{r} {s}");
    println!("The same address in both: {}", "?");
    println!("It's the address of order: {}", "?");
    println!("r and s are one variable: {}", "?");
}
