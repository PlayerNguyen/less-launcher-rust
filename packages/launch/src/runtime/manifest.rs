use std::fs;
use std::path::PathBuf;

use less_core::LogLevel;
use less_error::{Error, Result};
use less_minecraft::DownloadTask;
use less_paths::{AppPaths, safe_join};

use crate::error::io_context;
use crate::reporter::Reporter;

use super::links::resolve_link_target;
use super::types::RuntimeManifest;

pub(super) struct PreparedManifest {
    pub(super) component: String,
    pub(super) install_dir: PathBuf,
    pub(super) file_tasks: Vec<DownloadTask>,
    pub(super) links: Vec<(PathBuf, String)>,
    pub(super) executable_files: Vec<PathBuf>,
}

/// Validates a runtime manifest and prepares its directories, download tasks, links, and
/// executables.
///
/// # Arguments
///
/// * `paths` - Application paths used to resolve the runtime installation directory.
/// * `component` - Runtime component name that scopes the install directory and manifest paths.
/// * `manifest` - Runtime manifest describing files, links, and directories to prepare.
/// * `reporter` - Reporter used to log warnings for unknown manifest entry kinds.
///
/// # Returns
///
/// A `PreparedManifest` with download tasks, links, executable files, and install directory
/// information, or an error when a manifest entry is invalid or the filesystem operation fails.
///
/// # Examples
///
/// ```rust,ignore
/// let prepared = prepare_manifest(&paths, "java-runtime-gamma", &manifest, &mut reporter)?;
/// ```
pub(super) fn prepare_manifest(
    paths: &AppPaths,
    component: &str,
    manifest: &RuntimeManifest,
    reporter: &mut Reporter,
) -> Result<PreparedManifest> {
    let base_rel = format!("runtime/{component}");
    let base_rel_path = PathBuf::from(&base_rel);
    let install_dir = safe_join(&paths.runtime_dir(), component)?;
    fs::create_dir_all(&install_dir)?;

    let mut file_tasks = Vec::new();
    let mut links = Vec::new();
    let mut executable_files = Vec::new();
    for (name, file) in &manifest.files {
        if name.starts_with('/') || name.contains('\\') || name.contains('\0') {
            return Err(Error::InvalidInput(format!(
                "unsafe runtime manifest path: {name}"
            )));
        }
        let relative_path = format!("{base_rel}/{name}");
        // Validate both traversal and final location under the AppData root.
        let target = safe_join(paths.root(), &relative_path)?;
        match file.kind.as_str() {
            "directory" => {
                fs::create_dir_all(&target)
                    .map_err(|err| io_context("cannot create runtime directory", &target, &err))?;
            }
            "link" => {
                let link_target = file.target.as_deref().ok_or_else(|| {
                    Error::InvalidInput(format!("runtime link {name} is missing a target"))
                })?;
                resolve_link_target(&base_rel_path, &relative_path, link_target)?;
                links.push((target, link_target.to_string()));
            }
            "file" => {
                let raw = file.downloads.get("raw").ok_or_else(|| {
                    Error::InvalidInput(format!("runtime file {name} has no raw download"))
                })?;
                if raw.url.is_empty() {
                    return Err(Error::InvalidInput(format!(
                        "runtime file {name} has an empty download URL"
                    )));
                }
                file_tasks.push(DownloadTask {
                    path: relative_path.clone(),
                    url: raw.url.clone(),
                    sha1: raw.sha1.clone(),
                    size: raw.size,
                });
                if file.executable {
                    executable_files.push(target);
                }
            }
            other => {
                reporter.log(
                    LogLevel::Warn,
                    format!("[Runtime] Skipping unknown runtime entry type {other} for {name}"),
                );
            }
        }
    }
    Ok(PreparedManifest {
        component: component.to_string(),
        install_dir,
        file_tasks,
        links,
        executable_files,
    })
}
