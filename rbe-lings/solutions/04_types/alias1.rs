// Aliases document intent, but the compiler still sees `f64` everywhere: nothing stops you from
// passing `Seconds` where `Meters` is expected. A newtype struct would.
type Meters = f64;
type Seconds = f64;
type MetersPerSecond = f64;
type Route = Vec<Meters>;

fn speed(distance: Meters, time: Seconds) -> MetersPerSecond {
    distance / time
}

fn total(route: &Route) -> Meters {
    let mut sum = 0.0;
    for leg in route {
        sum += leg;
    }
    sum
}

fn main() {
    let route: Route = vec![100.0, 250.0, 50.0];
    println!("{} m at {} m/s", total(&route), speed(total(&route), 80.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_are_just_f64() {
        let plain: f64 = speed(100.0, 20.0);
        assert_eq!(plain, 5.0);
        let route: Vec<f64> = vec![1.5, 2.5];
        assert_eq!(total(&route), 4.0);
    }
}
