// Practises: the newtype idiom: wrapping a primitive in a tuple struct so the compiler can tell
// units apart; getting the value back out with `.0` or by destructuring.
// RBE: Generics → New Type Idiom

const KM_PER_MILE: f64 = 1.609344;

struct Miles(f64);
struct Kilometers(f64);

impl Miles {
    fn to_kilometers(&self) -> Kilometers {
        // TODO (1)
        todo!()
    }
}

impl Kilometers {
    fn to_miles(&self) -> Miles {
        // TODO (2)
        todo!()
    }
}

fn is_a_marathon(distance: &Miles) -> bool {
    distance.0 >= 26.2
}

fn total_km(legs: &[Kilometers]) -> f64 {
    let mut total = 0.0;
    for leg in legs {
        // TODO (3): unwrap the number by destructuring: `let Kilometers(km) = leg;`
        todo!()
    }
    total
}

fn main() {
    let run = Kilometers(42.195);
    // TODO (4): a type error, and a useful one: a plain `f64` would have been accepted silently.
    // Convert the distance; don't change `is_a_marathon`.
    println!("Marathon? {}", is_a_marathon(&run));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn conversions() {
        assert!(close(Miles(1.0).to_kilometers().0, 1.609344));
        assert!(close(Kilometers(16.09344).to_miles().0, 10.0));
    }

    #[test]
    fn marathons() {
        assert!(is_a_marathon(&Kilometers(42.195).to_miles()));
        assert!(!is_a_marathon(&Kilometers(21.1).to_miles()));
    }

    #[test]
    fn legs() {
        let legs = [Kilometers(5.0), Kilometers(2.5), Kilometers(0.5)];
        assert!(close(total_km(&legs), 8.0));
    }
}
