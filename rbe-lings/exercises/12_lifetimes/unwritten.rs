// GOAL
//   See when Rust fills in the wrong lifetime, or none, and write the right one yourself.
//
// DO
//   1. Repair `available`: its result consists of parts of `wishes`, not of the menu. Say so with
//      a lifetime in its first line.
//   2. Repair `state`: "open" and "closed" are part of the program and live as long as it runs.
//      Give the result the lifetime for that.
//
// RULES
//   - Change only the first lines of these two functions.
//
// PRINTS, when it's right
//   Some("cake 405") ["tea"] open
//
// `rbe` also runs the tests at the bottom of this file.

struct Menu {
    text: String,
}

impl Menu {
    /// The whole line that begins with this name.
    fn line(&self, name: &str) -> Option<&str> {
        for line in self.text.lines() {
            if line.starts_with(name) {
                return Some(line);
            }
        }
        None
    }

    /// Those of the wishes that we have. They're parts of `wishes`, not of the menu.
    // Step 1: this doesn't compile. Which one does the result come from?
    fn available(&self, wishes: &str) -> Vec<&str> {
        let mut found = Vec::new();
        for wish in wishes.split(',') {
            if self.line(wish).is_some() {
                found.push(wish);
            }
        }
        found
    }
}

// Step 2: "open" or "closed". Neither is made here, so it gives back a &str.
fn state(open: bool) -> &str {
    if open { "open" } else { "closed" }
}

fn main() {
    let menu = Menu {
        text: String::from("tea 350\ncake 405"),
    };
    println!(
        "{:?} {:?} {}",
        menu.line("cake"),
        menu.available("tea,soup"),
        state(true)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let wishes = ["tea", ",soup"].concat();
        let found = {
            let menu = Menu {
                text: String::from("tea 350\ncake 405"),
            };
            assert_eq!(menu.line("cake"), Some("cake 405"));
            menu.available(&wishes) // the menu ends here
        };
        assert_eq!(found, vec!["tea"]);
        assert_eq!(state(false), "closed");
    }
}
