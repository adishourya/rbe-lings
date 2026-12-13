// Practises: `type` aliases: a new name for an existing type, not a new type.
// RBE: Types → Aliasing

// TODO: this doesn't compile because the aliases are missing. Add:
//   `Meters` and `Seconds` as aliases for `f64`,
//   `MetersPerSecond` as an alias for `f64`,
//   `Route` as an alias for a `Vec` of `Meters`.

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
        // An alias is the same type, so plain f64s go in and come out.
        let plain: f64 = speed(100.0, 20.0);
        assert_eq!(plain, 5.0);
        let route: Vec<f64> = vec![1.5, 2.5];
        assert_eq!(total(&route), 4.0);
    }
}
