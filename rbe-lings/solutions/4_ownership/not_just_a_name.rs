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
        "a and b have the same variable address: {}",
        variable == variable_at(&b)
    );
    println!(
        "a and b have the same data address: {}",
        letters == letters_at(&b)
    );
}
