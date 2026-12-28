fn evidence(text: &String) -> (String, String) {
    (format!("{:p}", text), format!("{:p}", text.as_ptr()))
}

fn what_happened(before: &(String, String), after: &(String, String)) -> String {
    if before.1 != after.1 {
        String::from("cloned")
    } else if before.0 != after.0 {
        String::from("moved")
    } else {
        String::from("nothing")
    }
}

fn main() {
    let tea = String::from("Tea");
    let first = evidence(&tea);
    println!("{}", what_happened(&first, &evidence(&tea)));

    let copy = tea.clone();
    println!("{}", what_happened(&first, &evidence(&copy)));

    let mine = tea;
    println!("{}", what_happened(&first, &evidence(&mine)));
}
