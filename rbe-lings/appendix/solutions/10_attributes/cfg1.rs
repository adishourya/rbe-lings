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

// `#[cfg]` removes the version that can't compile before type checking, so a call to a
// Windows-only function is never seen by the compiler on other systems.
#[cfg(windows)]
fn platform_note() -> &'static str {
    windows_version()
}

#[cfg(not(windows))]
fn platform_note() -> &'static str {
    "not windows"
}

fn build_profile() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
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
