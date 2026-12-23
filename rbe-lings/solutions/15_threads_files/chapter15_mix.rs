use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;

fn read_month(path: &Path) -> Result<i32, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let text = fs::read_to_string(path).map_err(|e| format!("{name}: {e}"))?;
    let mut sum = 0;
    for line in text.lines() {
        let Some((_, cents)) = line.split_once(',') else {
            return Err(format!("{name}: no comma in {line}"));
        };
        sum += cents.parse::<i32>().map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(sum)
}

fn total(paths: &[PathBuf]) -> Result<i32, String> {
    thread::scope(|s| {
        let mut workers = Vec::new();
        for path in paths {
            workers.push(s.spawn(|| read_month(path)));
        }
        workers.into_iter().map(|w| w.join().unwrap()).sum()
    })
}

fn files_in(folder: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "csv") {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::temp_dir().join(format!("rbe-months-{}", std::process::id()));
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("march.csv"), "Tea,350\nCake,405\n")?;
    fs::write(folder.join("april.csv"), "Bus,280\n")?;
    fs::write(folder.join("notes.txt"), "not this one")?;
    println!("{}", total(&files_in(&folder)?)?);

    fs::write(folder.join("april.csv"), "Bus 280\n")?;
    if let Err(e) = total(&files_in(&folder)?) {
        println!("Error: {e}");
    }
    fs::remove_dir_all(&folder)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let folder = std::env::temp_dir().join(format!("rbe-months-test-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        for (name, text) in [
            ("b.csv", "Tea,350\nCake,405"),
            ("a.csv", "Bus,280"),
            ("c.txt", "x"),
        ] {
            fs::write(folder.join(name), text).unwrap();
        }
        let files = files_in(&folder).unwrap();
        let good = total(&files);
        fs::write(folder.join("b.csv"), "Tea 350").unwrap();
        let bad = total(&files);
        fs::remove_dir_all(&folder).unwrap();
        let gone = total(&files);
        assert_eq!(files.len(), 2);
        assert!(files[0].ends_with("a.csv"));
        assert_eq!(good.unwrap(), 1035);
        assert_eq!(bad.unwrap_err().to_string(), "b.csv: no comma in Tea 350");
        assert!(gone.unwrap_err().to_string().starts_with("a.csv: "));
    }
}
