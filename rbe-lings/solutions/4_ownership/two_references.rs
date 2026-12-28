fn main() {
    let order = String::from("Tea");
    let r = &order;
    let s = r;
    println!("{r} {s}");
    println!(
        "The same address in both: {}",
        format!("{:p}", r) == format!("{:p}", s)
    );
    println!(
        "It's the address of order: {}",
        format!("{:p}", s) == format!("{:p}", &order)
    );
    println!(
        "r and s are one variable: {}",
        format!("{:p}", &r) == format!("{:p}", &s)
    );
}
