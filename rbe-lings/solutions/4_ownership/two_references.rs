fn main() {
    let order = String::from("Tea");
    let r = &order;
    let s = r;
    println!("{r} {s}");
    println!(
        "r and s have the same data address: {}",
        format!("{:p}", r) == format!("{:p}", s)
    );
    println!(
        "The data address of r is the variable address of order: {}",
        format!("{:p}", r) == format!("{:p}", &order)
    );
    println!(
        "r and s have the same variable address: {}",
        format!("{:p}", &r) == format!("{:p}", &s)
    );
}
