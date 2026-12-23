enum Delivery {
    Pickup,
    Bike(i32),
    Parcel { grams: i32, express: bool },
}

impl Delivery {
    fn cents(&self) -> i32 {
        match self {
            Delivery::Pickup => 0,
            Delivery::Bike(km) => {
                let cents = km * 100;
                if cents < 300 { 300 } else { cents }
            }
            Delivery::Parcel { grams, express } => {
                let base = if *grams <= 2000 { 500 } else { 900 };
                if *express { base + 700 } else { base }
            }
        }
    }
}

fn main() {
    println!("{}", Delivery::Pickup.cents());
    println!("{}", Delivery::Bike(5).cents());
    println!(
        "{}",
        Delivery::Parcel {
            grams: 2500,
            express: true
        }
        .cents()
    );
}
