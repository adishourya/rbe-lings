enum Size {
    Small,
    Medium,
    Large,
}

fn cents(size: Size) -> i32 {
    match size {
        Size::Small => 250,
        Size::Medium => 300,
        Size::Large => 350,
    }
}

fn bigger(size: Size) -> Size {
    match size {
        Size::Small => Size::Medium,
        Size::Medium => Size::Large,
        Size::Large => Size::Large,
    }
}

fn main() {
    println!("{}", cents(Size::Medium));
    println!("{}", cents(bigger(Size::Medium)));
    println!("{}", cents(bigger(Size::Large)));
}
