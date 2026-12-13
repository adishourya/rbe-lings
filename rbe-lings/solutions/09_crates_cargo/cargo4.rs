#[derive(Debug, PartialEq)]
enum Directive {
    RerunIfChanged(String),
    RustcEnv { key: String, value: String },
    Warning(String),
    // A `cargo::` line with an instruction we don't model, e.g. "rustc-cfg=foo".
    Other(String),
}

fn parse_line(line: &str) -> Option<Directive> {
    // "cargo::x" also starts with "cargo:", so testing "cargo:" first would leave ":x" behind.
    // `?` returns `None` early when neither prefix matched: ordinary output, not a directive.
    let body = line
        .strip_prefix("cargo::")
        .or_else(|| line.strip_prefix("cargo:"))?;
    let Some((instruction, argument)) = body.split_once('=') else {
        return Some(Directive::Other(body.to_string()));
    };
    let directive = match instruction {
        "rerun-if-changed" => Directive::RerunIfChanged(argument.to_string()),
        "warning" => Directive::Warning(argument.to_string()),
        // `rustc-env` carries "KEY=VALUE"; if the `=` is missing, keep the line as unknown.
        "rustc-env" => match argument.split_once('=') {
            Some((key, value)) => Directive::RustcEnv {
                key: key.to_string(),
                value: value.to_string(),
            },
            None => Directive::Other(body.to_string()),
        },
        _ => Directive::Other(body.to_string()),
    };
    Some(directive)
}

fn rerun_if_changed(path: &str) -> String {
    format!("cargo::rerun-if-changed={path}")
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
