// GOAL
//   Practise the dyn compatibility rules (no generic methods, no `Self` by value, no receiver-less
//   functions in the vtable) and the two fixes: `where Self: Sized`, and replacing a generic
//   parameter with `&mut dyn ...`.
//
//   A tiny widget tree. `main` and the tests keep widgets in a `Vec<Box<dyn Widget>>`, and that
//   fails with E0038: "the trait `Widget` is not dyn compatible". Read the "...because" notes.
//
// DO
//   1. `named` has no receiver and returns `Self`. Keep it in the trait, but exclude it from the
//      vtable.
//   2. `with_label` returns `Self` by value: same fix.
//   3. `walk` is generic over `F`, and the tests DO call it through `dyn Widget`, so excluding it
//      is not an option. Change its parameter to a `&mut dyn FnMut(...)` (in the trait and in both
//      impls; the bodies barely change), then fix the call sites.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   window
//     toolbar
//       save
//       quit
//     ok
//
// `rbe` also runs the tests at the bottom of this file.

trait Widget {
    fn named(label: &str) -> Self;

    fn label(&self) -> &str;

    fn with_label(self, label: &str) -> Self;

    // Calls `f(depth, label)` for this widget and, depth-first, its children.
    fn walk<F: FnMut(usize, &str)>(&self, depth: usize, f: &mut F);
}

struct Button {
    label: String,
}

struct Panel {
    label: String,
    children: Vec<Box<dyn Widget>>,
}

impl Widget for Button {
    fn named(label: &str) -> Self {
        Button {
            label: label.to_string(),
        }
    }
    fn label(&self) -> &str {
        &self.label
    }
    fn with_label(self, label: &str) -> Self {
        Button::named(label)
    }
    fn walk<F: FnMut(usize, &str)>(&self, depth: usize, f: &mut F) {
        f(depth, &self.label);
    }
}

impl Widget for Panel {
    fn named(label: &str) -> Self {
        Panel {
            label: label.to_string(),
            children: Vec::new(),
        }
    }
    fn label(&self) -> &str {
        &self.label
    }
    fn with_label(mut self, label: &str) -> Self {
        self.label = label.to_string();
        self
    }
    fn walk<F: FnMut(usize, &str)>(&self, depth: usize, f: &mut F) {
        f(depth, &self.label);
        for child in &self.children {
            child.walk(depth + 1, f);
        }
    }
}

// One line per widget, indented two spaces per level.
fn outline(root: &dyn Widget) -> String {
    let mut out = String::new();
    root.walk(0, &mut |depth, label| {
        out.push_str(&"  ".repeat(depth));
        out.push_str(label);
        out.push('\n');
    });
    out
}

fn sample() -> Panel {
    let mut toolbar = Panel::named("toolbar");
    toolbar.children.push(Box::new(Button::named("save")));
    toolbar
        .children
        .push(Box::new(Button::named("x").with_label("quit")));
    let mut root = Panel::named("tmp").with_label("window");
    root.children.push(Box::new(toolbar));
    root.children.push(Box::new(Button::named("ok")));
    root
}

fn main() {
    print!("{}", outline(&sample()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_of_tree() {
        assert_eq!(
            outline(&sample()),
            "window\n  toolbar\n    save\n    quit\n  ok\n"
        );
    }

    #[test]
    fn walk_through_dyn() {
        let widgets: Vec<Box<dyn Widget>> = vec![Box::new(sample()), Box::new(Button::named("b"))];
        let mut count = 0;
        for w in &widgets {
            w.walk(0, &mut |_, _| count += 1);
        }
        assert_eq!(count, 6);
        assert_eq!(widgets[1].label(), "b");
    }
}
