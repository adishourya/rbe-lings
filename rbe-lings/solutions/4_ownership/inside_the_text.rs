fn address(text: &str) -> usize {
    text.as_ptr().addr()
}

fn starts_at(whole: &str, part: &str) -> usize {
    address(part) - address(whole)
}

fn is_inside(whole: &str, part: &str) -> bool {
    let end = address(whole) + whole.len();
    address(part) >= address(whole) && address(part) + part.len() <= end
}

fn main() {
    let date = String::from("2026-12-24");
    let month = &date[5..7];
    let copy = String::from(month);
    println!("{month} starts at {}", starts_at(&date, month));
    println!("The slice is inside: {}", is_inside(&date, month));
    println!("The copy is inside: {}", is_inside(&date, &copy));
}
