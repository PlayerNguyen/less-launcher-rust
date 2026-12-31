use std::path::{Path, PathBuf};

use less_error::Result;
use less_minecraft::{LibraryKind, ResolvedVersion};
use less_paths::safe_join;

/// One native jar to extract into the natives directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeArchive {
    pub path: PathBuf,
    pub excludes: Vec<String>,
}

/// Collects the native jars and extraction rules from a resolved version.
///
/// # Arguments
///
/// * `resolved` - Resolved Minecraft version containing the library list.
/// * `root` - Version root directory used to resolve relative library paths safely.
///
/// # Returns
///
/// A vector of `NativeArchive` descriptors with absolute paths and exclusion rules.
///
/// # Examples
///
/// ```rust,ignore
/// let archives = native_archives(&resolved, &root)?;
/// ```
pub fn native_archives(resolved: &ResolvedVersion, root: &Path) -> Result<Vec<NativeArchive>> {
    let mut archives = Vec::new();
    for library in &resolved.libraries {
        if !matches!(library.kind, LibraryKind::Native { .. }) {
            continue;
        }
        let path = safe_join(root, &library.relative_path)?;
        archives.push(NativeArchive {
            path,
            excludes: library.extract_excludes.clone(),
        });
    }
    Ok(archives)
}
