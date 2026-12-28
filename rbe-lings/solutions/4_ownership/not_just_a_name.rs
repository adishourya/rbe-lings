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
    println!("The same variable: {}", variable == variable_at(&b));
    println!("The same letters: {}", letters == letters_at(&b));
}
