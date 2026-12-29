fn main() {
    let order = String::from("Tea");
    let r = &order;
    let s = r;
    println!("{r} {s}");
    println!(
        "r and s store the same address: {}",
        format!("{:p}", r) == format!("{:p}", s)
    );
    println!(
        "The address in r is where order lives: {}",
        format!("{:p}", r) == format!("{:p}", &order)
    );
    println!(
        "r and s live in the same place: {}",
        format!("{:p}", &r) == format!("{:p}", &s)
    );
}
