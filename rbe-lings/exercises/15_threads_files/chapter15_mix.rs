// GOAL
//   Expenses are now kept in one file for each month. Read all of them at the same time.
//
// DO
//   1. Write `read_month(path)`: it adds up the cents of all lines like "Tea,350" in the file. An
//      error is a String that begins with the name of the file (without its folder) and ": ". Then
//      comes "no comma in " and the line, or the message of the system if the file can't be read.
//      If the amount isn't a number, say so in your own words.
//   2. Write `total(paths)`: it takes a `&[PathBuf]` and reads each file in a thread of its own,
//      with `read_month`. It gives back a `Result` with the sum of all, or the error of the first
//      path that has one, in the order of the paths.
//   3. Write `files_in(folder)`: it takes a `&Path`, and gives back a `Result` with a
//      `Vec<PathBuf>` of all .csv files in it, sorted. (`fs::read_dir` and `path.extension()`)
//
// RULES
//   - Use `thread::scope` for the threads.
//   - The errors of `total` and `files_in` must work with `?` in `main`, and with `to_string()`.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   1035
//   Error: april.csv: no comma in Bus 280
//
// `rbe` also runs the tests at the bottom of this file.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;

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
