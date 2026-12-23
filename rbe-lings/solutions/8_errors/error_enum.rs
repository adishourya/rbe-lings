#[derive(Debug, PartialEq)]
enum TicketError {
    UnknownZone(i32),
    TooLittle { missing: i32 },
}

fn price(zone: i32) -> Result<i32, TicketError> {
    match zone {
        1 => Ok(250),
        2 => Ok(400),
        _ => Err(TicketError::UnknownZone(zone)),
    }
}

fn buy(zone: i32, paid: i32) -> Result<i32, TicketError> {
    let price = price(zone)?;
    if paid < price {
        return Err(TicketError::TooLittle {
            missing: price - paid,
        });
    }
    Ok(paid - price)
}

fn message(error: &TicketError) -> String {
    match error {
        TicketError::UnknownZone(zone) => format!("There is no zone {zone}"),
        TicketError::TooLittle { missing } => format!("Please add {missing} cents"),
    }
}

fn main() {
    println!("{:?}", buy(1, 300));
    if let Err(e) = buy(9, 300) {
        println!("{}", message(&e));
    }
    if let Err(e) = buy(2, 350) {
        println!("{}", message(&e));
    }
}
