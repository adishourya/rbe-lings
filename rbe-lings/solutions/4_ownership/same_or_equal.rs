fn equal(a: &String, b: &String) -> bool {
    a == b
}

fn same(a: &String, b: &String) -> bool {
    std::ptr::eq(a, b)
}

fn main() {
    let mine = String::from("tea");
    let yours = String::from("tea");
    let look = &mine;
    println!(
        "mine and yours: equal {}, same {}",
        equal(&mine, &yours),
        same(&mine, &yours)
    );
    println!(
        "mine and look: equal {}, same {}",
        equal(&mine, look),
        same(&mine, look)
    );
}
