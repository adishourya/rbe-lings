//! Loading the course (course.toml + info.toml + the book's SUMMARY.md) and the learner's progress.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const COURSE_FILE: &str = "course.toml";
const INFO_FILE: &str = "info.toml";
pub const PROGRESS_FILE: &str = ".rbe-progress.toml";

#[derive(Deserialize)]
struct CourseFile {
    book: String,
    chapter: Vec<ChapterFile>,
}

#[derive(Deserialize)]
struct ChapterFile {
    title: String,
    steps: Vec<StepFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StepFile {
    read: Option<String>,
    exercise: Option<String>,
}

#[derive(Deserialize)]
struct InfoFile {
    exercises: Vec<InfoExercise>,
}

#[derive(Deserialize)]
struct InfoExercise {
    name: String,
    dir: Option<String>,
    #[serde(default = "yes")]
    test: bool,
    hint: String,
}

fn yes() -> bool {
    true
}

#[derive(Clone)]
pub struct Exercise {
    pub name: String,
    /// Relative to the course root.
    pub path: PathBuf,
    pub solution: PathBuf,
    pub test: bool,
    pub hint: String,
}

pub enum StepKind {
    Read { path: String, title: String },
    Exercise(Exercise),
}

pub struct Step {
    pub chapter: usize,
    pub kind: StepKind,
}

impl Step {
    /// Stable id used in the progress file.
    pub fn key(&self) -> String {
        match &self.kind {
            StepKind::Read { path, .. } => format!("read:{path}"),
            StepKind::Exercise(ex) => format!("exercise:{}", ex.name),
        }
    }

    pub fn title(&self) -> String {
        match &self.kind {
            StepKind::Read { title, .. } => title.clone(),
            StepKind::Exercise(ex) => format!("Exercise: {}", ex.name),
        }
    }
}

pub struct Course {
    pub root: PathBuf,
    /// Where progress is kept (the course root, except in tests).
    pub progress_file: PathBuf,
    pub book: PathBuf,
    pub chapters: Vec<String>,
    pub steps: Vec<Step>,
}

/// Find the course root: the nearest ancestor of the current directory with a course.toml
/// (or an `rbe-lings/` child that has one), falling back to where this tutor was built from.
pub fn find_root() -> Result<PathBuf> {
    let cwd = std::env::current_dir()?;
    for dir in cwd.ancestors() {
        if dir.join(COURSE_FILE).is_file() {
            return Ok(dir.to_path_buf());
        }
        let nested = dir.join("rbe-lings");
        if nested.join(COURSE_FILE).is_file() {
            return Ok(nested);
        }
    }
    let built_from = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    if built_from.join(COURSE_FILE).is_file() {
        return Ok(built_from.canonicalize()?);
    }
    bail!("couldn't find {COURSE_FILE}; run `rbe` from inside the rbe-lings directory")
}

/// `(path, title)` for every page linked from SUMMARY.md, in book order.
pub fn summary_pages(book: &Path) -> Result<Vec<(String, String)>> {
    let summary = fs::read_to_string(book.join("SUMMARY.md"))
        .with_context(|| format!("reading {}", book.join("SUMMARY.md").display()))?;
    let mut pages = Vec::new();
    for line in summary.lines() {
        let line = line.trim_start().trim_start_matches("- ");
        let Some(rest) = line.strip_prefix('[') else {
            continue;
        };
        let Some((title, rest)) = rest.split_once("](") else {
            continue;
        };
        let Some((path, _)) = rest.split_once(')') else {
            continue;
        };
        pages.push((path.to_string(), title.replace('`', "")));
    }
    Ok(pages)
}

impl Course {
    pub fn load(root: &Path) -> Result<Course> {
        let course: CourseFile = toml::from_str(
            &fs::read_to_string(root.join(COURSE_FILE)).context("reading course.toml")?,
        )
        .context("parsing course.toml")?;
        let info: InfoFile =
            toml::from_str(&fs::read_to_string(root.join(INFO_FILE)).context("reading info.toml")?)
                .context("parsing info.toml")?;

        let book = root.join(&course.book);
        let titles: BTreeMap<String, String> = summary_pages(&book)?.into_iter().collect();
        let exercises: BTreeMap<&str, &InfoExercise> = info
            .exercises
            .iter()
            .map(|e| (e.name.as_str(), e))
            .collect();

        let mut chapters = Vec::new();
        let mut steps = Vec::new();
        for (ci, chapter) in course.chapter.iter().enumerate() {
            chapters.push(chapter.title.clone());
            for step in &chapter.steps {
                let kind = match (&step.read, &step.exercise) {
                    (Some(path), None) => StepKind::Read {
                        title: titles.get(path).cloned().unwrap_or_else(|| path.clone()),
                        path: path.clone(),
                    },
                    (None, Some(name)) => {
                        let ex = exercises.get(name.as_str()).with_context(|| {
                            format!("course.toml names exercise `{name}`, which info.toml lacks")
                        })?;
                        let rel = match &ex.dir {
                            Some(dir) => PathBuf::from(dir).join(format!("{name}.rs")),
                            None => PathBuf::from(format!("{name}.rs")),
                        };
                        StepKind::Exercise(Exercise {
                            name: name.clone(),
                            path: Path::new("exercises").join(&rel),
                            solution: Path::new("solutions").join(&rel),
                            test: ex.test,
                            hint: ex.hint.trim().to_string(),
                        })
                    }
                    _ => bail!(
                        "a step in chapter `{}` must have exactly one of `read` or `exercise`",
                        chapter.title
                    ),
                };
                steps.push(Step { chapter: ci, kind });
            }
        }
        if steps.is_empty() {
            bail!("course.toml has no steps");
        }
        Ok(Course {
            root: root.to_path_buf(),
            progress_file: root.join(PROGRESS_FILE),
            book,
            chapters,
            steps,
        })
    }

    /// Problems with the course definition: pages or exercises missing, duplicated or dangling.
    pub fn verify(&self) -> Result<Vec<String>> {
        let mut problems = Vec::new();
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for step in &self.steps {
            *seen.entry(step.key()).or_default() += 1;
            match &step.kind {
                StepKind::Read { path, .. } => {
                    if !self.book.join(path).is_file() {
                        problems.push(format!("page {path} doesn't exist in the book"));
                    }
                }
                StepKind::Exercise(ex) => {
                    for p in [&ex.path, &ex.solution] {
                        if !self.root.join(p).is_file() {
                            problems.push(format!("{} doesn't exist", p.display()));
                        }
                    }
                }
            }
        }
        for (key, n) in &seen {
            if *n > 1 {
                problems.push(format!("{key} appears {n} times in course.toml"));
            }
        }
        for (path, _) in summary_pages(&self.book)? {
            if !seen.contains_key(&format!("read:{path}")) {
                problems.push(format!("book page {path} is not in course.toml"));
            }
        }
        let info: InfoFile = toml::from_str(&fs::read_to_string(self.root.join(INFO_FILE))?)?;
        for ex in info.exercises {
            if !seen.contains_key(&format!("exercise:{}", ex.name)) {
                problems.push(format!(
                    "exercise {} (info.toml) is not in course.toml",
                    ex.name
                ));
            }
        }
        Ok(problems)
    }
}

#[derive(Serialize, Deserialize, Default)]
pub struct Progress {
    /// Key of the step the learner was on.
    pub at: Option<String>,
    /// Keys of finished steps: pages read to the end, exercises passed.
    #[serde(default)]
    pub done: BTreeSet<String>,
}

impl Progress {
    pub fn load(file: &Path) -> Progress {
        fs::read_to_string(file)
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, file: &Path) -> Result<()> {
        fs::write(file, toml::to_string(self)?)?;
        Ok(())
    }
}
