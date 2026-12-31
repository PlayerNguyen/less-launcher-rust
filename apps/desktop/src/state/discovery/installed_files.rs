//! File matching helpers for installed Discovery resources.

use std::path::{Path, PathBuf};

use less_discovery::ResourceProject;

/// Returns files in the project's resource folder whose names match the project.
/// # Arguments
/// * `game_dir` - Instance game directory.
/// * `project` - Resource project to match.
/// # Returns
/// Paths of all matching files currently stored in the resource folder.
/// # Examples
/// ```rust,ignore
/// let files = matching_files(&game_dir, &project);
/// ```
pub(super) fn matching_files(game_dir: &Path, project: &ResourceProject) -> Vec<PathBuf> {
    let folder = game_dir.join(project.resource_type.folder_name());
    let Ok(entries) = std::fs::read_dir(&folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            matches_project(project, name).then(|| entry.path())
        })
        .collect()
}

/// Checks whether a file name matches a project slug or title prefix.
/// # Arguments
/// * `project` - Resource project to match.
/// * `name` - File name from the instance resource folder.
/// # Returns
/// `true` when `name` begins with the project slug or title followed by a separator.
/// # Examples
/// ```rust,ignore
/// let _ = matches_project(&project, "sodium-fabric-0.5.8.jar");
/// ```
fn matches_project(project: &ResourceProject, name: &str) -> bool {
    let lower = name.to_lowercase();
    let slug = project.slug.trim().to_lowercase();
    let title = project.title.trim().to_lowercase();
    matches_key(&lower, &slug) || matches_key(&lower, &title)
}

/// Checks whether a lowercased file name starts with `key` at a boundary.
/// # Arguments
/// * `lower` - Lowercased file name.
/// * `key` - Lowercased project slug or title.
/// # Returns
/// `true` when the prefix ends the name or is followed by a separator/digit.
/// # Examples
/// ```rust,ignore
/// assert!(matches_key("sodium-fabric.jar", "sodium"));
/// ```
fn matches_key(lower: &str, key: &str) -> bool {
    if key.is_empty() {
        return false;
    }
    let Some(rest) = lower.strip_prefix(key) else {
        return false;
    };
    rest.is_empty()
        || rest.starts_with('-')
        || rest.starts_with('_')
        || rest.starts_with(' ')
        || rest.starts_with('.')
        || rest.starts_with('+')
        || rest.chars().next().is_some_and(|c| c.is_ascii_digit())
}
