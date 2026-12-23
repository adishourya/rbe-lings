fn highest(amounts: &[i32]) -> Option<i32> {
    if amounts.is_empty() {
        return None;
    }
    let mut most = amounts[0];
    for cents in amounts {
        if *cents > most {
            most = *cents;
        }
    }
    Some(most)
}

fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn price(name: &str) -> Option<i32> {
    match name {
        "tea" => Some(350),
        "cake" => Some(405),
        _ => None,
    }
}

fn main() {
    println!("{:?} {:?}", highest(&[3, 9, 4]), highest(&[]));
    println!("{:?} {:?}", divide(9, 2), divide(9, 0));
    println!("{:?} {:?}", price("tea"), price("soup"));
}
