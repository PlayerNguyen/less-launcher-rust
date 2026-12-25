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
