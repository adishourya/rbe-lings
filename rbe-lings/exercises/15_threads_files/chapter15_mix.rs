use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;

// Expenses are now kept in one file for each month. All of them are read at the same time.
//
// TODO:
// - `read_month(path)`: adds up lines like "Tea,350". Every error should say which file it's from,
//   like "march.csv: no comma in Tea 350" or "april.csv: " and the message of the system.
// - `total(paths)`: one thread for each file. The sum of all, or the first error, in the order of
//   the paths.
// - `files_in(folder)`: the paths of all .csv files in it, sorted. (`fs::read_dir`,
//   `path.extension()`)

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
