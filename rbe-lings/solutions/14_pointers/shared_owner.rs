use std::rc::Rc;

struct Team {
    name: String,
}

struct Player {
    name: String,
    team: Rc<Team>,
}

fn join(name: &str, team: &Rc<Team>) -> Player {
    Player {
        name: String::from(name),
        team: Rc::clone(team),
    }
}

fn same_team(a: &Player, b: &Player) -> bool {
    Rc::ptr_eq(&a.team, &b.team)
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
