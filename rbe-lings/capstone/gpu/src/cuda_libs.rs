//! Finds the CUDA driver library and NVRTC, so you don't have to set `LD_LIBRARY_PATH`. (Given.)
//!
//! cudarc opens `libcuda.so.1` and `libnvrtc.so.13` by name, so normally only the system's
//! library path (and `LD_LIBRARY_PATH`) is searched. If a library can't be found that way, this
//! looks in the usual places, and opens it there by its full path. A later `dlopen` by name then
//! finds the copy that's already loaded (the dynamic loader matches it by its soname), and cudarc
//! uses that.
//!
//! Where it looks, in order:
//! 1. `$CUDA_PATH` and `$CUDA_HOME` (`lib64/`, `lib/`);
//! 2. links in the capstone workspace whose name starts with `.cuda`, e.g. the `.cuda-nvrtc-lib`
//!    that `nix build ... -o .cuda-nvrtc` makes (it also keeps nix from garbage-collecting it);
//! 3. `/run/opengl-driver/lib` (NixOS), `/usr/local/cuda/lib64`, `/opt/cuda/lib64`,
//!    `/usr/lib/wsl/lib` (WSL);
//! 4. on Nix, the newest `cuda_nvrtc-*-lib` in `/nix/store`.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The libraries, by the names cudarc asks for (their sonames).
const LIBS: [&str; 2] = ["libcuda.so.1", "libnvrtc.so.13"];

/// Loads each library that can't be found by name from wherever it is found; does nothing the
/// second time. The libraries stay loaded for the life of the process.
pub(crate) fn preload() {
    static LOADED: OnceLock<Vec<libloading::Library>> = OnceLock::new();
    LOADED.get_or_init(|| {
        LIBS.iter()
            .filter(|name| open(Path::new(name)).is_none())
            .filter_map(|name| {
                search_dirs()
                    .into_iter()
                    .find_map(|dir| open(&dir.join(name)))
            })
            .collect()
    });
}

fn open(path: &Path) -> Option<libloading::Library> {
    // A path with no `/` is looked up the way the system loader always does; a full path is
    // opened only if it exists.
    if path.components().count() > 1 && !path.exists() {
        return None;
    }
    // SAFETY: loading the CUDA libraries runs no initialisation code that could be unsound here;
    // cudarc would load these same files.
    unsafe { libloading::Library::new(path) }.ok()
}

fn search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for var in ["CUDA_PATH", "CUDA_HOME"] {
        if let Some(root) = std::env::var_os(var) {
            let root = PathBuf::from(root);
            dirs.push(root.join("lib64"));
            dirs.push(root.join("lib"));
        }
    }
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    dirs.extend(
        entries(&workspace)
            .into_iter()
            .filter(|p| file_name(p).starts_with(".cuda"))
            .map(|p| p.join("lib")),
    );
    for dir in [
        "/run/opengl-driver/lib",
        "/usr/local/cuda/lib64",
        "/opt/cuda/lib64",
        "/usr/lib/wsl/lib",
    ] {
        dirs.push(PathBuf::from(dir));
    }
    let mut nix: Vec<PathBuf> = entries(Path::new("/nix/store"))
        .into_iter()
        .filter(|p| {
            let name = file_name(p);
            name.contains("-cuda_nvrtc-") && name.ends_with("-lib")
        })
        .collect();
    // Newest version first: the name is `<hash>-cuda<X>-cuda_nvrtc-<version>-lib`.
    nix.sort_by_key(|p| {
        let name = file_name(p);
        let version = name.split("-cuda_nvrtc-").nth(1).unwrap_or("");
        std::cmp::Reverse(
            version
                .split(|c: char| !c.is_ascii_digit())
                .filter_map(|n| n.parse::<u32>().ok())
                .collect::<Vec<_>>(),
        )
    });
    dirs.extend(nix.into_iter().map(|p| p.join("lib")));
    dirs
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|it| it.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default()
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}
