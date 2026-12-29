fn variable_at(text: &String) -> String {
    format!("{:p}", text)
}

fn letters_at(text: &String) -> String {
    format!("{:p}", text.as_ptr())
}

fn main() {
    let a = String::from("Hello!");
    let variable = variable_at(&a);
    let letters = letters_at(&a);

    let b = a;
    println!("{b}");
    println!(
        "a and b live in the same place: {}",
        variable == variable_at(&b)
    );
    println!(
        "Their letters are in the same place: {}",
        letters == letters_at(&b)
    );
}
