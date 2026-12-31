use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use less_error::Result;
use less_paths::AppPaths;

use crate::error::{check_cancelled, io_context};
use crate::model::LaunchStage;
use crate::reporter::Reporter;

use super::archive::NativeArchive;
use super::entries::extract_archive;

/// Extracts all native archives into `target`, staging under `<root>/cache/tmp`.
///
/// # Arguments
///
/// * `paths` - Application paths used for the scratch staging directory.
/// * `archives` - Native archives to extract in order.
/// * `target` - Destination natives directory installed atomically from staging.
/// * `cancel` - Cancellation flag checked between archives and steps.
/// * `reporter` - Reporter updated with extraction/installing stages and progress.
///
/// # Returns
///
/// `Ok(())` once the natives directory is installed, or an error if extraction or
/// installation fails; nothing is returned on success.
///
/// # Examples
///
/// ```rust,ignore
/// extract_natives(&paths, &archives, &target, &cancel, &mut reporter)?;
/// ```
pub fn extract_natives(
    paths: &AppPaths,
    archives: &[NativeArchive],
    target: &Path,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<()> {
    if archives.is_empty() {
        // Still ensure an empty natives directory exists so `-Djava.library.path` is valid.
        fs::create_dir_all(target)?;
        return Ok(());
    }
    reporter.set_stage(LaunchStage::Extracting, true);
    reporter.emit(true);
    let staging = paths.scratch_path("natives");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::create_dir_all(&staging)?;
    let result = (|| -> Result<()> {
        for archive in archives {
            check_cancelled(|| cancel.load(Ordering::SeqCst))?;
            extract_archive(&archive.path, &staging, &archive.excludes, cancel)?;
        }
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        reporter.set_stage(LaunchStage::Installing, true);
        reporter.emit(true);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        if target.exists() {
            fs::remove_dir_all(target)
                .map_err(|err| io_context("cannot replace natives directory", target, &err))?;
        }
        fs::rename(&staging, target)
            .map_err(|err| io_context("cannot install natives into", target, &err))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

#[cfg(test)]
#[path = "test_extract.rs"]
mod tests;
