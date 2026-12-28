fn text_view(part: &str) -> (usize, usize) {
    (size_of::<&str>(), size_of_val(part))
}

fn number_view(part: &[i32]) -> (usize, usize) {
    (size_of::<&[i32]>(), size_of_val(part))
}

fn main() {
    let date = String::from("2026-12-24");
    let (view, letters) = text_view(&date[0..4]);
    println!("Year: {view} and {letters}");
    let (view, letters) = text_view(&date);
    println!("Date: {view} and {letters}");

    let week = [350, 0, 1200, 480, 2350, 999, 0];
    let (view, numbers) = number_view(&week[5..]);
    println!("Weekend: {view} and {numbers}");

    println!(
        "Address and length: {}",
        size_of::<&str>() == size_of::<&String>() + size_of::<usize>()
    );
    println!(
        "Only an address: {}",
        size_of::<&[i32; 7]>() == size_of::<&String>()
    );
}
