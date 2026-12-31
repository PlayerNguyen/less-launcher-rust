//! Streaming download with progress, cancellation and SHA-256 verification.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use less_error::{Error, Result};
use less_hasher::{HashAlgorithm, hash_file_with, matches_hex};
use less_http_client::HttpClient;

use crate::asset::is_safe_asset_name;
use crate::model::ReleaseAsset;

mod stream;

use stream::{check_cancelled, stream_to_part};

/// Verifies that `path` has the expected SHA-256 hex digest.
///
/// # Arguments
///
/// * `path` - File whose SHA-256 digest should be computed.
/// * `expected` - Expected SHA-256 hex digest, compared case-insensitively.
///
/// # Returns
///
/// `Ok(())` when the digests match, otherwise an I/O or `Error::InvalidInput` mismatch error.
///
/// # Examples
///
/// ```rust,ignore
/// verify_file_sha256(&archive_path, expected_digest)?;
/// ```
pub fn verify_file_sha256(path: &Path, expected: &str) -> Result<()> {
    let actual = hash_file_with(path, HashAlgorithm::Sha256, || Ok(()))?;
    if matches_hex(&actual, expected) {
        Ok(())
    } else {
        Err(Error::InvalidInput(format!(
            "SHA-256 mismatch for {}: expected {expected}, got {actual}",
            path.display()
        )))
    }
}

/// Downloads `asset` into `dest_dir/<asset.name>`, reporting `(bytes_written, total)`.
///
/// The file is written to a `.part` sibling, verified against the reported asset size and the
/// optional `expected_sha256`, then renamed into place. Cancellation or any failure removes the
/// partial file.
///
/// # Arguments
///
/// * `client` - HTTP client used to request the asset.
/// * `asset` - Release asset metadata and expected size.
/// * `dest_dir` - Directory where the final asset file is written.
/// * `expected_sha256` - Optional expected SHA-256 digest for verification.
/// * `cancel` - Optional atomic flag used to abort the transfer.
/// * `on_progress` - Callback receiving bytes written and optional total size.
///
/// # Returns
///
/// The final downloaded file path, or an HTTP/I/O/validation/cancellation error.
///
/// # Examples
///
/// ```rust,ignore
/// let path = download_asset(&client, &asset, &cache_dir, Some(digest), None, |_, _| {})?;
/// ```
pub fn download_asset<F>(
    client: &HttpClient,
    asset: &ReleaseAsset,
    dest_dir: &Path,
    expected_sha256: Option<&str>,
    cancel: Option<&AtomicBool>,
    mut on_progress: F,
) -> Result<PathBuf>
where
    F: FnMut(u64, Option<u64>),
{
    check_cancelled(cancel)?;
    if !is_safe_asset_name(&asset.name) {
        return Err(Error::InvalidInput(format!(
            "unsafe asset name: {:?}",
            asset.name
        )));
    }
    fs::create_dir_all(dest_dir)?;
    let final_path = dest_dir.join(&asset.name);
    let part_path = dest_dir.join(format!("{}.part", asset.name));
    let _ = fs::remove_file(&part_path);

    let result = stream_to_part(
        client,
        asset,
        &part_path,
        expected_sha256,
        cancel,
        &mut on_progress,
    );
    if let Err(error) = result {
        let _ = fs::remove_file(&part_path);
        return Err(error);
    }
    check_cancelled(cancel)?;
    if let Err(error) = fs::rename(&part_path, &final_path) {
        let _ = fs::remove_file(&part_path);
        return Err(error.into());
    }
    Ok(final_path)
}

#[cfg(test)]
#[path = "test_download.rs"]
mod tests;
