//! Finds the Vulkan loader on Linux, so you don't have to set `LD_LIBRARY_PATH`. (Given.)
//!
//! wgpu opens `libvulkan.so.1` by name. Most distributions have it on the library path. NixOS
//! doesn't, so if it can't be found that way, this looks for it and opens it by its full path; a
//! later `dlopen` by name then finds the copy that's already loaded. macOS and Windows don't need
//! any of this: Metal and Direct3D 12 are part of the system.

#[cfg(not(target_os = "linux"))]
pub(crate) fn preload() {}

#[cfg(target_os = "linux")]
pub(crate) fn preload() {
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;

    const NAME: &str = "libvulkan.so.1";
    static LOADED: OnceLock<Option<libloading::Library>> = OnceLock::new();

    // SAFETY: this is the library wgpu itself would load; its initialisation has no preconditions.
    let open = |path: &Path| unsafe { libloading::Library::new(path) }.ok();
    let entries = |dir: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .map(|it| it.filter_map(|e| e.ok().map(|e| e.path())).collect())
            .unwrap_or_default()
    };
    let named = |p: &PathBuf, f: &dyn Fn(&str) -> bool| {
        p.file_name().and_then(|n| n.to_str()).is_some_and(f)
    };

    LOADED.get_or_init(|| {
        if let Some(lib) = open(Path::new(NAME)) {
            return Some(lib);
        }
        // Links made by `nix build ... -o .vulkan-loader` in capstone/, then the nix store.
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut dirs = entries(&workspace);
        dirs.retain(|p| named(p, &|n| n.starts_with(".vulkan")));
        let mut store = entries(Path::new("/nix/store"));
        store.retain(|p| named(p, &|n| n.contains("-vulkan-loader-")));
        dirs.extend(store);
        // A 32-bit copy fails to open, and the search moves on to the next one.
        dirs.iter()
            .map(|dir| dir.join("lib").join(NAME))
            .filter(|path| path.exists())
            .find_map(|path| open(&path))
    });
}
