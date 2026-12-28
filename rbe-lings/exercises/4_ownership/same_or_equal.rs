// "The same" can mean two things: equal letters, or one and the same text.
//
// TODO: write both functions.
// - `equal(a, b)`: do they have the same letters?
// - `same(a, b)`: are they one and the same text, in one place? (`std::ptr::eq`)

fn equal(a: &String, b: &String) -> bool {
    false
}

fn same(a: &String, b: &String) -> bool {
    false
}

fn main() {
    let mine = String::from("tea");
    let yours = String::from("tea");
    let look = &mine;
    println!(
        "mine and yours: {} {}",
        equal(&mine, &yours),
        same(&mine, &yours)
    );
    println!(
        "mine and look: {} {}",
        equal(&mine, look),
        same(&mine, look)
    );
}
