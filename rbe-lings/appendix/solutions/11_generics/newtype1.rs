const KM_PER_MILE: f64 = 1.609344;

// Same data as an `f64`, different types: mixing them up is now a compile error.
struct Miles(f64);
struct Kilometers(f64);

impl Miles {
    fn to_kilometers(&self) -> Kilometers {
        Kilometers(self.0 * KM_PER_MILE)
    }
}

impl Kilometers {
    fn to_miles(&self) -> Miles {
        Miles(self.0 / KM_PER_MILE)
    }
}

fn is_a_marathon(distance: &Miles) -> bool {
    distance.0 >= 26.2
}

fn total_km(legs: &[Kilometers]) -> f64 {
    let mut total = 0.0;
    for leg in legs {
        // `leg` is a `&Kilometers`, so `km` binds as a `&f64`; `f64 += &f64` works.
        let Kilometers(km) = leg;
        total += km;
    }
    total
}

fn main() {
    let run = Kilometers(42.195);
    println!("Marathon? {}", is_a_marathon(&run.to_miles()));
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
