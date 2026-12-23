use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;

fn add(path: &Path, line: &str) -> io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)?;
    writeln!(file, "{line}")
}

fn entries(path: &Path) -> io::Result<Vec<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text.lines().map(String::from).collect()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

fn longest(from: impl BufRead) -> io::Result<Option<String>> {
    let mut best: Option<String> = None;
    for line in from.lines() {
        let line = line?;
        if best.as_ref().is_none_or(|b| line.len() > b.len()) {
            best = Some(line);
        }
    }
    Ok(best)
}

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!("rbe-diary-{}.txt", std::process::id()));
    println!("{:?}", entries(&path)?);
    add(&path, "had tea")?;
    add(&path, "had cake")?;
    println!("{:?}", entries(&path)?);
    println!("{:?}", longest(io::BufReader::new(fs::File::open(&path)?))?);
    fs::remove_file(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let path = std::env::temp_dir().join(format!("rbe-diary-test-{}.txt", std::process::id()));
        assert_eq!(entries(&path).unwrap(), Vec::<String>::new());
        add(&path, "one").unwrap();
        add(&path, "two").unwrap();
        let lines = entries(&path).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(lines, vec!["one", "two"]);
        assert!(
            entries(&std::env::temp_dir()).is_err(),
            "a folder isn't a diary"
        );
        assert_eq!(
            longest("a\nccc\nbb".as_bytes()).unwrap(),
            Some(String::from("ccc"))
        );
        assert_eq!(longest("".as_bytes()).unwrap(), None);
    }
}
