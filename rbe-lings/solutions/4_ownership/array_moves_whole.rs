fn main() {
    let week = [350, 0, 1200, 480, 999];
    let mut copy = week;
    println!(
        "The numbers of week and copy are in the same place: {}",
        format!("{:p}", &week[0]) == format!("{:p}", &copy[0])
    );
    copy[0] = 0;
    println!("week starts with {}, copy with {}", week[0], copy[0]);

    let order = String::from("Tea");
    let letters = format!("{:p}", order.as_ptr());
    let mine = order;
    println!(
        "{mine}: the letters of order and mine are in the same place: {}",
        letters == format!("{:p}", mine.as_ptr())
    );
}
