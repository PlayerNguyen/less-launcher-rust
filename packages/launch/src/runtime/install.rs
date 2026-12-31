use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use less_core::LogLevel;
use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_paths::AppPaths;

use crate::download::download_task;
use crate::error::check_cancelled;
use crate::model::LaunchStage;
use crate::reporter::Reporter;

use super::COMPLETE_MARKER;
use super::java::find_java_in_dir;
use super::links::create_runtime_link;
use super::manifest::PreparedManifest;

/// Downloads and installs a prepared runtime manifest into its target directory.
///
/// # Arguments
///
/// * `client` - HTTP client used to download runtime files.
/// * `paths` - Application paths used by the download helpers.
/// * `prepared` - Prepared manifest listing files, executables, links and install directory.
/// * `verify_every_launch` - Whether existing files should be re-hashed during download.
/// * `cancel` - Cancellation flag checked between file downloads.
/// * `reporter` - Reporter receiving totals, stage updates and log lines.
///
/// # Returns
///
/// The path to the installed Java executable, or an error if downloads, links or lookup fail.
///
/// # Examples
///
/// ```rust,ignore
/// let java = install_prepared_manifest(&client, &paths, prepared, false, &cancel, &mut reporter)?;
/// ```
pub(super) fn install_prepared_manifest(
    client: &HttpClient,
    paths: &AppPaths,
    prepared: PreparedManifest,
    verify_every_launch: bool,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<PathBuf> {
    let runtime_bytes = prepared
        .file_tasks
        .iter()
        .filter_map(|task| task.size)
        .sum::<u64>();
    reporter.add_total(runtime_bytes);
    reporter.set_stage(LaunchStage::Downloading, true);
    reporter.emit(true);
    for task in &prepared.file_tasks {
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        download_task(
            client,
            paths,
            task,
            cancel,
            verify_every_launch,
            reporter,
        )?;
    }

    reporter.set_stage(LaunchStage::Installing, true);
    reporter.emit(true);
    #[cfg(unix)]
    for executable in &prepared.executable_files {
        if executable.is_file() {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(executable, fs::Permissions::from_mode(0o755))
                .map_err(|err| crate::error::io_context("cannot mark runtime executable", executable, &err))?;
        }
    }
    #[cfg(not(unix))]
    let _ = &prepared.executable_files;

    for (link_path, target) in prepared.links {
        create_runtime_link(&link_path, &target)?;
    }
    fs::write(prepared.install_dir.join(COMPLETE_MARKER), b"complete")?;
    let executable = find_java_in_dir(&prepared.install_dir).ok_or_else(|| {
        Error::NotFound(format!(
            "java executable inside official runtime {} (expected bin/{})",
            prepared.component,
            less_jre::java_executable_name()
        ))
    })?;
    reporter.log(
        LogLevel::Info,
        format!(
            "[Runtime] Installed Java at {}",
            executable.display()
        ),
    );
    Ok(executable)
}
