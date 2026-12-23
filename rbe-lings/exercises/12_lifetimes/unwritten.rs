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
    // TODO: this doesn't compile. Which one does the result come from?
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

// TODO: "open" or "closed". Neither is made here, so give back a &str. Which lifetime does it have?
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
