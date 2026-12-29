// Practises: what a build script (`build.rs`) is and how it talks to Cargo: by printing lines
// that start with `cargo::` (or the older `cargo:`) to stdout. Everything else it prints is just
// kept in `target/debug/build/<pkg>/output`.
// RBE: Cargo → Build Scripts
//
// An exercise can't have its own build.rs, so here you write the Cargo side: a parser for the
// lines a build script prints. Some real directives:
//   cargo::rerun-if-changed=src/schema.json   run the script again only if this file changes
//   cargo::rustc-env=GIT_HASH=abc123          set an env var for the crate (read with `env!`)
//   cargo::warning=libfoo not found           show a warning to whoever is building
// Cargo, in turn, gives the script inputs through env vars such as OUT_DIR and TARGET.

#[derive(Debug, PartialEq)]
enum Directive {
    RerunIfChanged(String),
    RustcEnv { key: String, value: String },
    Warning(String),
    // A `cargo::` line with an instruction we don't model, e.g. "rustc-cfg=foo".
    Other(String),
}

// TODO: turn one line of build-script output into a `Directive`.
//   - Lines that start with neither "cargo::" nor "cargo:" are not directives: `None`.
//   - After the prefix comes "<instruction>=<argument>". `split_once('=')` splits at the FIRST
//     `=`, which matters for rustc-env, whose argument is itself "KEY=VALUE".
//   - A directive with no `=` at all is `Other` with the whole text after the prefix.
// Check for "cargo::" before "cargo:" (why?).
fn parse_line(line: &str) -> Option<Directive> {
    todo!()
}

// TODO: the line a build script would print to ask for a rerun when `path` changes (new syntax).
fn rerun_if_changed(path: &str) -> String {
    todo!()
}

fn main() {
    let output = [
        "compiling schema...",
        "cargo::rerun-if-changed=src/schema.json",
        "cargo:rustc-env=GIT_HASH=abc123",
    ];
    for line in output {
        println!("{line:45} => {:?}", parse_line(line));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_output() {
        assert_eq!(parse_line("compiling schema..."), None);
        assert_eq!(parse_line(""), None);
    }

    #[test]
    fn rerun() {
        assert_eq!(
            parse_line("cargo::rerun-if-changed=build.rs"),
            Some(Directive::RerunIfChanged("build.rs".to_string()))
        );
        assert_eq!(
            parse_line("cargo:rerun-if-changed=src/a.txt"),
            Some(Directive::RerunIfChanged("src/a.txt".to_string()))
        );
    }

    #[test]
    fn env() {
        assert_eq!(
            parse_line("cargo::rustc-env=GIT_HASH=abc=123"),
            Some(Directive::RustcEnv {
                key: "GIT_HASH".to_string(),
                value: "abc=123".to_string()
            })
        );
    }

    #[test]
    fn warning_and_other() {
        assert_eq!(
            parse_line("cargo::warning=libfoo not found"),
            Some(Directive::Warning("libfoo not found".to_string()))
        );
        assert_eq!(
            parse_line("cargo::rustc-cfg=has_foo"),
            Some(Directive::Other("rustc-cfg=has_foo".to_string()))
        );
        assert_eq!(
            parse_line("cargo::nonsense"),
            Some(Directive::Other("nonsense".to_string()))
        );
    }

    #[test]
    fn round_trip() {
        let line = rerun_if_changed("src/schema.json");
        assert_eq!(line, "cargo::rerun-if-changed=src/schema.json");
        assert_eq!(
            parse_line(&line),
            Some(Directive::RerunIfChanged("src/schema.json".to_string()))
        );
    }
}
