use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use less_error::Result;
use less_http_client::HttpClient;

use crate::error::io_context;
use crate::model::LaunchStage;
use crate::reporter::Reporter;

use super::checksum::ChecksumKind;
use super::stream::stream_url_to_file;

/// Downloads a standalone URL (for example a JRE archive) to `dest`, verifying optional SHA-256.
///
/// # Arguments
///
/// * `client` - HTTP client used to fetch the URL.
/// * `dest` - Final destination path for the downloaded file.
/// * `url` - Source URL to download.
/// * `expected_size` - Optional expected byte size to validate against the response and download.
/// * `expected_sha256` - Optional expected SHA-256 hex digest of the file.
/// * `cancel` - Atomic cancellation flag polled while downloading.
/// * `reporter` - Progress reporter updated with stage changes and download progress.
///
/// # Returns
///
/// `Ok(())` once the file is moved into `dest`, otherwise an error for cancellation, HTTP/IO
/// failures, size mismatches or checksum mismatches.
///
/// # Examples
///
/// ```rust,ignore
/// download_url_verified(
///     client,
///     &dest,
///     url,
///     Some(size),
///     Some(sha256),
///     &cancel,
///     reporter,
/// )?;
/// ```
pub fn download_url_verified(
    client: &HttpClient,
    dest: &Path,
    url: &str,
    expected_size: Option<u64>,
    expected_sha256: Option<&str>,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<()> {
    reporter.set_stage(LaunchStage::Downloading, true);
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let part = dest.with_extension("part");
    let result = stream_url_to_file(
        client,
        url,
        &part,
        expected_size,
        ChecksumKind::Sha256(expected_sha256.map(str::to_string)),
        cancel,
        reporter,
    );
    match result {
        Ok(()) => {
            if dest.exists() {
                let _ = fs::remove_file(dest);
            }
            fs::rename(&part, dest)
                .map_err(|err| io_context("cannot move downloaded archive into", dest, &err))?;
            Ok(())
        }
        Err(err) => {
            let _ = fs::remove_file(&part);
            Err(err)
        }
    }
}
