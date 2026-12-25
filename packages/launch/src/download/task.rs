use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use less_error::Result;
use less_hasher::{HashAlgorithm, hash_file_with, matches_hex};
use less_http_client::HttpClient;
use less_minecraft::DownloadTask;
use less_paths::{AppPaths, safe_join};

use crate::error::{check_cancelled, io_context};
use crate::model::LaunchStage;
use crate::reporter::Reporter;

use super::checksum::ChecksumKind;
use super::stream::stream_url_to_file;

/// Computes the SHA-1 of a file, checking cancellation and emitting throttled progress between
/// chunks so large verifications show the `Verifying` stage in the UI.
pub fn sha1_file(
    path: &Path,
    cancel: &AtomicBool,
    reporter: Option<&mut Reporter>,
) -> Result<String> {
    let mut reporter = reporter;
    hash_file_with(path, HashAlgorithm::Sha1, || {
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        if let Some(reporter) = reporter.as_deref_mut() {
            reporter.emit(false);
        }
        Ok(())
    })
}

/// Downloads `task` into the AppData root, verifying size/SHA-1 and handling cache hits.
///
/// When `verify_existing` is `false` (the default), an existing file whose size matches the
/// manifest metadata is accepted as a cache hit without re-hashing it. When `true`, every
/// existing file is re-hashed and a SHA-1 mismatch triggers a fresh download.
pub fn download_task(
    client: &HttpClient,
    paths: &AppPaths,
    task: &DownloadTask,
    cancel: &AtomicBool,
    verify_existing: bool,
    reporter: &mut Reporter,
) -> Result<()> {
    let target = safe_join(paths.root(), &task.path)?;
    let expected_size = task.size;

    if target.is_file() {
        let actual_size = fs::metadata(&target).map(|meta| meta.len()).unwrap_or(0);
        let size_ok = expected_size.is_none_or(|size| size == actual_size);
        if size_ok {
            if verify_existing {
                reporter.set_stage(LaunchStage::Verifying, false);
                let hash_ok = match task.sha1.as_deref().filter(|sha| !sha.trim().is_empty()) {
                    Some(expected) => {
                        let actual = sha1_file(&target, cancel, Some(reporter))?;
                        matches_hex(&actual, expected)
                    }
                    None => true,
                };
                if hash_ok {
                    let counted = expected_size.unwrap_or(actual_size);
                    reporter.record_cache_hit(counted);
                    reporter.emit(false);
                    return Ok(());
                }
            } else {
                // Fast path: trust the cached file after the size check, no SHA-1 re-read.
                reporter.record_cache_hit(expected_size.unwrap_or(actual_size));
                return Ok(());
            }
        }
        // Stale/corrupted file: remove and redownload.
        fs::remove_file(&target)
            .map_err(|err| io_context("cannot remove stale file", &target, &err))?;
    }

    reporter.set_stage(LaunchStage::Downloading, false);
    let part = paths.scratch_path("download").with_extension("part");
    ensure_parent_path(&target)?;

    let result = stream_url_to_file(
        client,
        &task.url,
        &part,
        task.size,
        ChecksumKind::Sha1(task.sha1.clone()),
        cancel,
        reporter,
    );

    match result {
        Ok(()) => {
            if target.exists() {
                fs::remove_file(&target)
                    .map_err(|err| io_context("cannot replace file", &target, &err))?;
            }
            fs::rename(&part, &target)
                .map_err(|err| io_context("cannot move downloaded file into", &target, &err))?;
            Ok(())
        }
        Err(err) => {
            let _ = fs::remove_file(&part);
            Err(err)
        }
    }
}

fn ensure_parent_path(target: &Path) -> Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| io_context("cannot create directory", parent, &err))?;
    }
    Ok(())
}
