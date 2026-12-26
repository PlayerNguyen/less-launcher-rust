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
