// GOAL
//   Let several players share one team, without copying it.
//
// DO
//   1. Make a struct `Player` with a `name` (String) and a `team` that it shares (`Rc<Team>`).
//   2. Write `join(name, team)`: it takes a `&str` and a `&Rc<Team>`, and gives back a `Player`
//      who shares this team.
//   3. Write `same_team(a, b)`: it takes two references to players, and gives back whether they
//      share one and the same team. Two teams that only have the same name don't count.
//      (`Rc::ptr_eq`)
//
// RULES
//   - Leave `Team`, `main` and the tests as they are, and never copy a team.
//
// PRINTS, when it's right
//   Ann and Ben: true
//   red has 2 players
//
// `rbe` also runs the tests at the bottom of this file.

use std::rc::Rc;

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
