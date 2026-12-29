fn text_view(part: &str) -> (usize, usize) {
    (size_of::<&str>(), size_of_val(part))
}

fn number_view(part: &[i32]) -> (usize, usize) {
    (size_of::<&[i32]>(), size_of_val(part))
}

fn main() {
    let date = String::from("2026-12-24");
    let (slice, letters) = text_view(&date[0..4]);
    println!("Year: {slice} bytes for the slice, {letters} for its letters");
    let (slice, letters) = text_view(&date);
    println!("Date: {slice} bytes for the slice, {letters} for its letters");

    let week = [350, 0, 1200, 480, 2350, 999, 0];
    let (slice, numbers) = number_view(&week[5..]);
    println!("Weekend: {slice} bytes for the slice, {numbers} for its numbers");

    println!(
        "A &str is as big as an address and a length: {}",
        size_of::<&str>() == size_of::<&String>() + size_of::<usize>()
    );
    println!(
        "A &[i32; 7] is as big as one address: {}",
        size_of::<&[i32; 7]>() == size_of::<&String>()
    );
}
