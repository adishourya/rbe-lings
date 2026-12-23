use std::rc::Rc;

// Players share their team. Nothing here may copy a team.
//
// TODO:
// - `Player` has a name and shares a `Team`.
// - `join(name, team)` makes a player who shares this team.
// - `same_team(a, b)`: do they really share one, or do two teams just look the same? (`Rc::ptr_eq`)

struct Team {
    name: String,
}

fn main() {
    let red = Rc::new(Team {
        name: String::from("red"),
    });
    let ann = join("Ann", &red);
    let ben = join("Ben", &red);
    println!("{} and {}: {}", ann.name, ben.name, same_team(&ann, &ben));
    println!(
        "{} has {} players",
        ann.team.name,
        Rc::strong_count(&red) - 1
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let red = Rc::new(Team {
            name: String::from("red"),
        });
        let ann = join("Ann", &red);
        {
            let ben = join("Ben", &red);
            assert!(same_team(&ann, &ben));
            assert_eq!(Rc::strong_count(&red), 3);
        }
        assert_eq!(Rc::strong_count(&red), 2);
        let other = join(
            "Cem",
            &Rc::new(Team {
                name: String::from("red"),
            }),
        );
        assert!(!same_team(&ann, &other));
        drop(red);
        assert_eq!((ann.name.as_str(), ann.team.name.as_str()), ("Ann", "red"));
    }
}
