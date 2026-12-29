// Practises: choosing between a struct and an enum, and designing both yourself.
// RBE: Custom Types, Structures, Enums
//
// An online shop keeps its parcels like this, the way you might in Python or C:
//
//     struct Parcel {
//         id: u32,
//         state: i32,              // 0 = packing, 1 = on its way, 2 = delivered
//         courier: Option<String>, // only if state is 1
//         days_left: Option<u32>,  // only if state is 1
//         signed_by: Option<String>, // only if state is 2
//     }
//
// Nothing stops state 7, or a parcel that's still being packed but already signed for. Design it
// so that such parcels can't exist. Say it in words first: a parcel has an id AND a state. It is
// being packed, OR on its way with a courier and a number of days left, OR delivered and signed
// for by somebody.

enum State {
    Packing,
    OnItsWay { courier: String, days_left: u32 },
    Delivered { signed_by: String },
}

struct Parcel {
    id: u32,
    state: State,
}

/// "Parcel 7 is being packed", "Parcel 7 arrives in 2 days with PostNord" or
/// "Parcel 7 was signed for by Ada".
fn describe(parcel: &Parcel) -> String {
    let id = parcel.id;
    match &parcel.state {
        State::Packing => format!("Parcel {id} is being packed"),
        State::OnItsWay { courier, days_left } => {
            format!("Parcel {id} arrives in {days_left} days with {courier}")
        }
        State::Delivered { signed_by } => format!("Parcel {id} was signed for by {signed_by}"),
    }
}

/// A day goes by: a parcel on its way has one day less to go, but never fewer than 0. Nothing
/// changes for the others.
fn next_day(parcel: &mut Parcel) {
    if let State::OnItsWay { days_left, .. } = &mut parcel.state {
        *days_left = days_left.saturating_sub(1);
    }
}

fn main() {
    let mut parcel = Parcel {
        id: 7,
        state: State::OnItsWay {
            courier: "PostNord".to_string(),
            days_left: 2,
        },
    };
    println!("{}", describe(&parcel));
    next_day(&mut parcel);
    parcel.state = State::Delivered {
        signed_by: "Ada".to_string(),
    };
    println!("{}", describe(&parcel));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_its_way(days_left: u32) -> Parcel {
        let courier = "PostNord".to_string();
        Parcel {
            id: 7,
            state: State::OnItsWay { courier, days_left },
        }
    }

    #[test]
    fn descriptions() {
        let packing = Parcel {
            id: 12,
            state: State::Packing,
        };
        assert_eq!(describe(&packing), "Parcel 12 is being packed");
        assert_eq!(
            describe(&on_its_way(2)),
            "Parcel 7 arrives in 2 days with PostNord"
        );
        let signed_by = "Ada".to_string();
        let delivered = Parcel {
            id: 7,
            state: State::Delivered { signed_by },
        };
        assert_eq!(describe(&delivered), "Parcel 7 was signed for by Ada");
    }

    #[test]
    fn days_go_by() {
        let mut parcel = on_its_way(1);
        next_day(&mut parcel);
        assert!(matches!(parcel.state, State::OnItsWay { days_left: 0, .. }));
        next_day(&mut parcel);
        assert!(matches!(parcel.state, State::OnItsWay { days_left: 0, .. }));
    }

    #[test]
    fn other_states_stay_the_same() {
        let mut parcel = Parcel {
            id: 1,
            state: State::Packing,
        };
        next_day(&mut parcel);
        assert!(matches!(parcel.state, State::Packing));
    }
}
