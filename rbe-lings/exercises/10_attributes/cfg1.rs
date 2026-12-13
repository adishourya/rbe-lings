// Practises: conditional compilation with `#[cfg(...)]` vs the `cfg!(...)` macro, which only
// evaluates to `true` or `false` and removes nothing.
// RBE: Attributes → cfg

// Compiled only on Linux...
#[cfg(target_os = "linux")]
fn os_name() -> &'static str {
    "linux"
}

// ...and this one everywhere else. Exactly one `os_name` exists in any build.
#[cfg(not(target_os = "linux"))]
fn os_name() -> &'static str {
    "not linux"
}

// Only exists in Windows builds.
#[cfg(windows)]
fn windows_version() -> &'static str {
    "windows"
}

// TODO: this doesn't compile (unless you're on Windows). `cfg!` keeps both branches in the
// program, so the `if` branch still has to compile, and on other systems `windows_version`
// doesn't exist. Use `#[cfg(...)]` instead, so the branch that can't compile is removed: e.g.
// two versions of `platform_note`, like `os_name` above.
fn platform_note() -> &'static str {
    if cfg!(windows) {
        windows_version()
    } else {
        "not windows"
    }
}

// TODO: return "debug" when `debug_assertions` is on (the default for `cargo build`/`cargo
// test`) and "release" otherwise. Both branches compile fine everywhere, so `cfg!` is the
// simple choice here.
fn build_profile() -> &'static str {
    todo!()
}

fn main() {
    println!(
        "{}, {}, {} build",
        os_name(),
        platform_note(),
        build_profile()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os() {
        let expected = if cfg!(target_os = "linux") {
            "linux"
        } else {
            "not linux"
        };
        assert_eq!(os_name(), expected);
    }

    #[test]
    fn note() {
        let expected = if cfg!(windows) {
            "windows"
        } else {
            "not windows"
        };
        assert_eq!(platform_note(), expected);
    }

    // `#[cfg]` works on tests too: only one of these two exists in any build.
    #[cfg(debug_assertions)]
    #[test]
    fn debug_profile() {
        assert_eq!(build_profile(), "debug");
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn release_profile() {
        assert_eq!(build_profile(), "release");
    }
}
