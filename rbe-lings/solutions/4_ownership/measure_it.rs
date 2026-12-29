fn variable(text: &String) -> usize {
    size_of_val(text)
}

fn on_heap(text: &String) -> usize {
    text.capacity()
}

fn main() {
    let short = String::from("Tea");
    let long = "Tea ".repeat(250);
    println!(
        "Short: {} bytes in the variable, {} on the heap",
        variable(&short),
        on_heap(&short)
    );
    println!(
        "Long: {} bytes in the variable, {} on the heap",
        variable(&long),
        on_heap(&long)
    );
    println!(
        "A String is as big as three addresses: {}",
        size_of::<String>() == 3 * size_of::<&String>()
    );
}
