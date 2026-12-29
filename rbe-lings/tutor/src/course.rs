//! Loading the course (course.toml, info.toml, capstone milestones, the book's SUMMARY.md and our
//! own lessons) and the learner's progress.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const COURSE_FILE: &str = "course.toml";
const INFO_FILE: &str = "info.toml";
const LESSONS_DIR: &str = "lessons";
/// Our notes around book pages: `notes/<page>` goes with the book's `<page>`.
const NOTES_DIR: &str = "notes";
/// The line in a note where the book page goes.
const NOTE_PAGE_MARK: &str = "<!-- page -->";
const CAPSTONE_DIR: &str = "capstone";
pub const PROGRESS_FILE: &str = ".rbe-progress.toml";

#[derive(Deserialize)]
struct CourseFile {
    book: String,
    chapter: Vec<ChapterFile>,
}

#[derive(Deserialize)]
struct ChapterFile {
    title: String,
    /// An optional chapter (the primer) never locks the exercises after it.
    #[serde(default)]
    optional: bool,
    steps: Vec<StepFile>,
}

/// One step: exactly one of these keys.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StepFile {
    /// A page of the book, relative to `book`.
    read: Option<String>,
    /// One of our own pages, relative to `lessons/`.
    lesson: Option<String>,
    /// An exercise from info.toml.
    exercise: Option<String>,
    /// A capstone milestone from capstone/milestones/*.toml.
    milestone: Option<String>,
}

#[derive(Deserialize)]
struct InfoFile {
    exercises: Vec<InfoExercise>,
}

#[derive(Deserialize)]
struct InfoExercise {
    name: String,
    dir: Option<String>,
    /// The files of an exercise that has several, in the directory named after it. The first one
    /// is the crate root.
    #[serde(default)]
    files: Vec<String>,
    /// The exercise is a package of its own: where its Cargo.toml is, in that directory.
    package: Option<String>,
    #[serde(default = "yes")]
    test: bool,
    /// The tests are in `checks/`, out of the learner's sight: tests aren't taught yet.
    #[serde(default)]
    hidden_tests: bool,
    hint: String,
    #[serde(flatten)]
    rules: Rules,
}

/// What an exercise asks for besides building and running without a panic. Before
/// tests are taught, exercises are checked by what they print.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Rules {
    /// Must be in the code (comments don't count), as often as it's listed.
    pub require: Vec<String>,
    /// Must not be in the code.
    pub forbid: Vec<String>,
    /// The program must print this.
    pub expect: Option<String>,
    /// The program must not print this.
    pub avoid: Option<String>,
    /// `expect` is an answer: don't show it.
    pub quiz: bool,
    /// What to say when `require`, `forbid` or `avoid` isn't met.
    pub rule: Option<String>,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize)]
struct MilestoneFile {
    #[serde(default)]
    milestone: Vec<MilestoneDef>,
}

#[derive(Deserialize)]
struct MilestoneDef {
    name: String,
    title: String,
    #[serde(rename = "crate")]
    crate_name: String,
    test: String,
    files: Vec<String>,
    hint: String,
}

/// How a task is checked.
#[derive(Clone)]
pub enum Check {
    /// A single-file exercise: a bin of the exercises package.
    Exercise { test: bool, hidden: bool },
    /// An exercise that's a whole package, with its own Cargo.toml in this directory.
    Package { dir: PathBuf },
    /// A capstone milestone: a test file of a crate in the capstone workspace.
    Milestone { crate_name: String, test: String },
}

/// Something the learner solves: an exercise (one file) or a capstone milestone (one or more files).
#[derive(Clone)]
pub struct Task {
    pub name: String,
    pub title: String,
    /// Files the learner edits, relative to the course root.
    pub files: Vec<PathBuf>,
    /// The reference solution of each file in `files`, same order.
    pub solutions: Vec<PathBuf>,
    pub hint: String,
    pub check: Check,
    pub rules: Rules,
}

impl Task {
    pub fn is_milestone(&self) -> bool {
        matches!(self.check, Check::Milestone { .. })
    }
}

pub enum StepKind {
    /// A page to read: a book page or one of our lessons.
    Read {
        key: String,
        file: PathBuf,
        /// Our note on a book page, if there is one: why the idea exists, when to use it, and how
        /// it compares with C.
        note: Option<PathBuf>,
        title: String,
    },
    Task(Task),
}

pub struct Step {
    pub chapter: usize,
    /// Whether the step's chapter is optional: its exercises don't gate later ones.
    pub optional: bool,
    /// A rough estimate of the time the step takes, in minutes (see `estimate_minutes`).
    pub minutes: u32,
    pub kind: StepKind,
}

impl Step {
    /// Stable id used in the progress file.
    pub fn key(&self) -> String {
        match &self.kind {
            StepKind::Read { key, .. } => key.clone(),
            StepKind::Task(t) if t.is_milestone() => format!("milestone:{}", t.name),
            StepKind::Task(t) => format!("exercise:{}", t.name),
        }
    }

    pub fn title(&self) -> String {
        match &self.kind {
            StepKind::Read { title, .. } => title.clone(),
            StepKind::Task(t) if t.is_milestone() => format!("Milestone: {}", t.title),
            StepKind::Task(t) => format!("Exercise: {}", t.name),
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

/// A lesson's title: its first `# ` heading.
fn lesson_title(file: &Path) -> String {
    fs::read_to_string(file)
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("# ").map(|t| t.replace('`', "")))
        })
        .unwrap_or_else(|| file.display().to_string())
}

fn load_milestones(root: &Path) -> Result<BTreeMap<String, Task>> {
    let mut tasks = BTreeMap::new();
    let dir = root.join(CAPSTONE_DIR).join("milestones");
    let Ok(entries) = fs::read_dir(&dir) else {
        return Ok(tasks);
    };
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let file: MilestoneFile = toml::from_str(&fs::read_to_string(&path)?)
            .with_context(|| format!("parsing {}", path.display()))?;
        for m in file.milestone {
            let cap = Path::new(CAPSTONE_DIR);
            let task = Task {
                files: m.files.iter().map(|f| cap.join(f)).collect(),
                solutions: m
                    .files
                    .iter()
                    .map(|f| cap.join("solutions").join(f))
                    .collect(),
                hint: m.hint.trim().to_string(),
                check: Check::Milestone {
                    crate_name: m.crate_name,
                    test: m.test,
                },
                rules: Rules::default(),
                title: m.title,
                name: m.name.clone(),
            };
            if task.files.is_empty() {
                bail!("milestone {} lists no files", m.name);
            }
            tasks.insert(m.name, task);
        }
    }
    Ok(tasks)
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
        let milestones = load_milestones(root)?;

        let mut chapters = Vec::new();
        let mut steps = Vec::new();
        for (ci, chapter) in course.chapter.iter().enumerate() {
            chapters.push(chapter.title.clone());
            for step in &chapter.steps {
                let kind = match (&step.read, &step.lesson, &step.exercise, &step.milestone) {
                    (Some(path), None, None, None) => StepKind::Read {
                        key: format!("read:{path}"),
                        file: book.join(path),
                        note: Some(root.join(NOTES_DIR).join(path)).filter(|n| n.is_file()),
                        title: titles.get(path).cloned().unwrap_or_else(|| path.clone()),
                    },
                    (None, Some(path), None, None) => {
                        let file = root.join(LESSONS_DIR).join(path);
                        StepKind::Read {
                            key: format!("lesson:{path}"),
                            title: lesson_title(&file),
                            file,
                            note: None,
                        }
                    }
                    (None, None, Some(name), None) => {
                        let ex = exercises.get(name.as_str()).with_context(|| {
                            format!("course.toml names exercise `{name}`, which info.toml lacks")
                        })?;
                        let dir = PathBuf::from(ex.dir.as_deref().unwrap_or(""));
                        let files: Vec<PathBuf> = if ex.files.is_empty() {
                            vec![dir.join(format!("{name}.rs"))]
                        } else {
                            ex.files.iter().map(|f| dir.join(name).join(f)).collect()
                        };
                        let under =
                            |top: &str| files.iter().map(|f| Path::new(top).join(f)).collect();
                        StepKind::Task(Task {
                            name: name.clone(),
                            title: name.clone(),
                            files: under("exercises"),
                            solutions: under("solutions"),
                            hint: ex.hint.trim().to_string(),
                            check: match &ex.package {
                                Some(sub) => Check::Package {
                                    // `components` drops the `.` of a package at the top.
                                    dir: Path::new("exercises")
                                        .join(&dir)
                                        .join(name)
                                        .join(sub)
                                        .components()
                                        .collect(),
                                },
                                None => Check::Exercise {
                                    test: ex.test,
                                    hidden: ex.hidden_tests,
                                },
                            },
                            rules: ex.rules.clone(),
                        })
                    }
                    (None, None, None, Some(name)) => {
                        StepKind::Task(milestones.get(name).cloned().with_context(|| {
                            format!("course.toml names milestone `{name}`, which no capstone/milestones/*.toml defines")
                        })?)
                    }
                    _ => bail!(
                        "a step in chapter `{}` must have exactly one of read, lesson, exercise, milestone",
                        chapter.title
                    ),
                };
                steps.push(Step {
                    chapter: ci,
                    optional: chapter.optional,
                    minutes: estimate_minutes(root, &kind),
                    kind,
                });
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

    /// Problems with the course definition: pages, lessons, exercises or milestones missing,
    /// duplicated or dangling.
    pub fn verify(&self) -> Result<Vec<String>> {
        let mut problems = Vec::new();
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for step in &self.steps {
            *seen.entry(step.key()).or_default() += 1;
            match &step.kind {
                StepKind::Read { file, key, .. } => {
                    if !file.is_file() {
                        problems.push(format!("{key}: {} doesn't exist", file.display()));
                    }
                }
                StepKind::Task(t) => {
                    for p in t.files.iter().chain(&t.solutions) {
                        if !self.root.join(p).is_file() {
                            problems.push(format!("{}: {} doesn't exist", t.name, p.display()));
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
        // The pages of the book are an appendix: either all of them are in the course, or none.
        let has_book = seen.keys().any(|k| k.starts_with("read:"));
        for (path, _) in summary_pages(&self.book)? {
            if has_book && !seen.contains_key(&format!("read:{path}")) {
                problems.push(format!("book page {path} is not in course.toml"));
            }
        }
        let lessons = self.root.join(LESSONS_DIR);
        for file in md_files(&lessons) {
            let rel = file
                .strip_prefix(&lessons)
                .unwrap_or(&file)
                .to_string_lossy()
                .to_string();
            if !seen.contains_key(&format!("lesson:{rel}")) {
                problems.push(format!("lesson {rel} is not in course.toml"));
            }
        }
        let notes = self.root.join(NOTES_DIR);
        for file in md_files(&notes) {
            let rel = file
                .strip_prefix(&notes)
                .unwrap_or(&file)
                .to_string_lossy()
                .to_string();
            if !seen.contains_key(&format!("read:{rel}")) {
                problems.push(format!("note {rel} has no book page in course.toml"));
            }
            if split_note(&fs::read_to_string(&file)?).is_none() {
                problems.push(format!("note {rel} has no `{NOTE_PAGE_MARK}` line"));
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
        for name in load_milestones(&self.root)?.keys() {
            if !seen.contains_key(&format!("milestone:{name}")) {
                problems.push(format!("milestone {name} is not in course.toml"));
            }
        }
        Ok(problems)
    }
}

/// A note's two halves: what to show before the book page, and after it.
pub fn split_note(note: &str) -> Option<(&str, &str)> {
    note.split_once(NOTE_PAGE_MARK)
        .map(|(before, after)| (before.trim(), after.trim()))
}

fn md_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                out.extend(md_files(&path));
            } else if path.extension().is_some_and(|e| e == "md") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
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

/// A rough time estimate for a step, in minutes, from its size:
/// - a page (with our note on it) or lesson: prose at about 180 words a minute, code at about 6 lines a minute;
/// - an exercise: 3 minutes plus one for every 4 lines of code above its tests (comments and
///   blank lines not counted), between 5 and 20;
/// - a milestone: 20 minutes plus 12 for every `todo!()` left in its files (or `// TODO` in a
///   GPU kernel), between 30 and 240.
pub fn estimate_minutes(root: &Path, kind: &StepKind) -> u32 {
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    match kind {
        StepKind::Read { file, note, .. } => {
            let text = read(file) + "\n" + &note.as_deref().map(read).unwrap_or_default();
            let (mut words, mut code_lines, mut in_code) = (0usize, 0usize, false);
            for line in text.lines() {
                if line.trim_start().starts_with("```") {
                    in_code = !in_code;
                } else if in_code {
                    code_lines += usize::from(!line.trim().is_empty());
                } else {
                    words += line.split_whitespace().count();
                }
            }
            ((words as f32 / 180.0 + code_lines as f32 / 6.0).ceil() as u32).max(1)
        }
        StepKind::Task(t) => {
            if t.is_milestone() {
                let todos: usize = t
                    .files
                    .iter()
                    .map(|f| {
                        let text = read(&root.join(f));
                        match f.extension().and_then(|e| e.to_str()) {
                            Some("cu" | "wgsl") => text.matches("// TODO").count(),
                            _ => text.matches("todo!(").count(),
                        }
                    })
                    .sum();
                (20 + 12 * todos as u32).clamp(30, 240)
            } else {
                let text: String = t.files.iter().map(|f| read(&root.join(f))).collect();
                let code = text.split("#[cfg(test)]").next().unwrap_or("");
                let lines = code
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty() && !l.starts_with("//"))
                    .count() as u32;
                (3 + lines / 4).clamp(5, 20)
            }
        }
    }
}

/// "~6 min", "~1 h 20 min", "~85 h".
pub fn format_minutes(m: u32) -> String {
    match m {
        0..60 => format!("~{m} min"),
        60..600 if m % 60 >= 5 => format!("~{} h {} min", m / 60, (m % 60) / 5 * 5),
        _ => format!("~{} h", (m + 30) / 60),
    }
}
