//! Filesystem cleanup for permanently deleted profiles.

use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use less_profile::Profile;

use crate::state::LessState;

/// Paths and instance ids involved in one permanent profile deletion.
pub(super) struct CleanupScope<'a> {
    pub profile_id: &'a str,
    pub saved: Option<&'a Profile>,
    pub instance_ids: &'a [String],
    pub other_instance_ids: &'a HashSet<String>,
    pub other_profile_ids: &'a [String],
    pub other_saved_dirs: &'a [PathBuf],
}

/// Removes the profile's instance game folders and profile instances directory.
///
/// Shared folders owned by other profiles and shared app data are never touched.
/// Returns a joined error message when any cleanup step failed.
///
/// # Arguments
///
/// * `state` - Launcher state used to resolve the shared AppData root.
/// * `scope` - Profile id, saved profile data, owned instance ids and paths protected because
///   they belong to other profiles.
///
/// # Returns
///
/// `None` when all removals succeeded, or `Some(message)` containing semicolon-joined errors
/// for any folders that could not be removed safely.
///
/// # Examples
///
/// ```rust,ignore
/// let error = remove_profile_data(state, &CleanupScope { /* fields */ });
/// ```
pub(super) fn remove_profile_data(state: &LessState, scope: &CleanupScope<'_>) -> Option<String> {
    let root = match state.app_data_root() {
        Ok(root) => root,
        Err(error) => return Some(error),
    };
    let instances_root = root.join("instances");
    let protected = protected_paths(&instances_root, scope);
    let mut errors = Vec::new();
    for id in scope.instance_ids {
        if scope.other_instance_ids.contains(id) {
            continue;
        }
        match less_launch::safe_join(&instances_root, id) {
            Ok(folder) => remove_dir_if_exists(&folder, &protected, &mut errors),
            Err(error) => errors.push(format!("instance {id}: {error}")),
        }
    }
    match profile_dir(&instances_root, scope) {
        Ok(dir) => remove_dir_if_exists(&dir, &protected, &mut errors),
        Err(error) => errors.push(error),
    }
    if errors.is_empty() {
        None
    } else {
        Some(errors.join("; "))
    }
}

/// Resolves the instances directory belonging to the profile in `scope`.
///
/// # Arguments
///
/// * `instances_root` - Root directory under which profile instance folders live.
/// * `scope` - Cleanup scope whose saved profile may specify a custom instances directory.
///
/// # Returns
///
/// `Ok(PathBuf)` with the validated profile directory, or `Err(String)` when the directory is
/// unsafe or outside the instances root.
///
/// # Examples
///
/// ```rust,ignore
/// let dir = profile_dir(&instances_root, &scope)?;
/// ```
fn profile_dir(instances_root: &Path, scope: &CleanupScope<'_>) -> Result<PathBuf, String> {
    if let Some(custom) = scope
        .saved
        .and_then(|profile| profile.instances_dir.as_deref())
    {
        return validate_custom_dir(instances_root, custom);
    }
    less_launch::safe_join(instances_root, scope.profile_id)
        .map_err(|error| format!("profile {}: {error}", scope.profile_id))
}

/// Validates that a profile's custom instances directory is safely inside the instances root.
///
/// # Arguments
///
/// * `instances_root` - Root instances directory that must contain the target.
/// * `custom` - Custom profile instances directory to validate.
///
/// # Returns
///
/// `Ok(PathBuf)` containing the original custom path when it is lexically/canonically inside
/// the instances root, or `Err(String)` describing why it is rejected.
///
/// # Examples
///
/// ```rust,ignore
/// let dir = validate_custom_dir(&instances_root, Path::new("/data/instances/custom"))?;
/// ```
fn validate_custom_dir(instances_root: &Path, custom: &Path) -> Result<PathBuf, String> {
    let invalid = || {
        format!(
            "profile instances directory is not inside the instances folder: {}",
            custom.display()
        )
    };
    if custom
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(invalid());
    }
    let root = normalize_path(instances_root);
    let target = normalize_path(custom);
    let lexically_inside = target != root && target.starts_with(&root);
    let canonically_inside = match fs::canonicalize(custom) {
        Ok(canonical) => fs::canonicalize(instances_root)
            .map(|base| canonical != base && canonical.starts_with(&base))
            .unwrap_or(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => lexically_inside,
        Err(_) => false,
    };
    if !canonically_inside {
        return Err(invalid());
    }
    Ok(custom.to_path_buf())
}

/// Normalizes a path lexically by removing `.` and resolving `..` components without touching
/// the filesystem.
///
/// # Arguments
///
/// * `path` - Filesystem path to normalize.
///
/// # Returns
///
/// A new `PathBuf` with current-directory components dropped and parent components resolved as
/// far as possible.
///
/// # Examples
///
/// ```rust,ignore
/// let normalized = normalize_path(Path::new("/data/instances/../instances/a"));
/// assert_eq!(normalized, Path::new("/data/instances/a"));
/// ```
fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Collects normalized paths that must not be deleted during a profile cleanup.
///
/// # Arguments
///
/// * `instances_root` - Root instances directory used to resolve other profiles' instance ids.
/// * `scope` - Cleanup scope containing other instance ids, profile ids and saved custom dirs.
///
/// # Returns
///
/// A `HashSet<PathBuf>` of normalized paths owned by remaining profiles.
///
/// # Examples
///
/// ```rust,ignore
/// let protected = protected_paths(&instances_root, &scope);
/// ```
fn protected_paths(instances_root: &Path, scope: &CleanupScope<'_>) -> HashSet<PathBuf> {
    let mut protected = HashSet::new();
    for id in scope
        .other_instance_ids
        .iter()
        .chain(scope.other_profile_ids.iter())
    {
        if let Ok(path) = less_launch::safe_join(instances_root, id) {
            protected.insert(normalize_path(&path));
        }
    }
    for dir in scope.other_saved_dirs {
        protected.insert(normalize_path(dir));
    }
    protected
}

/// Removes a file or directory if it exists and is not protected, collecting any errors.
///
/// # Arguments
///
/// * `path` - Filesystem path to remove when present.
/// * `protected` - Normalized paths that must be left untouched.
/// * `errors` - Error message collector that receives removal or metadata failures.
///
/// # Returns
///
/// Nothing is returned; the path is skipped when protected or missing, otherwise it is removed
/// and any failure is appended to `errors`.
///
/// # Examples
///
/// ```rust,ignore
/// let mut errors = Vec::new();
/// remove_dir_if_exists(Path::new("/data/instances/old"), &protected, &mut errors);
/// ```
fn remove_dir_if_exists(path: &Path, protected: &HashSet<PathBuf>, errors: &mut Vec<String>) {
    if protected.contains(&normalize_path(path)) {
        return;
    }
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => {
            errors.push(format!("{}: {error}", path.display()));
            return;
        }
    };
    let result = if metadata.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    if let Err(error) = result {
        errors.push(format!("{}: {error}", path.display()));
    }
}
