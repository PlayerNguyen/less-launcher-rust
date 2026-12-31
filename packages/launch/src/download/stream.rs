use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use less_error::{Error, Result};
use less_hasher::Hasher;
use less_http_client::HttpClient;

use crate::error::{check_cancelled, io_context};
use crate::reporter::Reporter;

use super::checksum::{ChecksumKind, verify_checksum};

/// Streams a URL into a partial file while tracking hashes, size and progress.
///
/// # Arguments
///
/// * `client` - HTTP client used to issue the download request.
/// * `url` - Source URL to stream.
/// * `part` - Destination path for the partial download file.
/// * `expected_size` - Optional expected byte size checked against the response and streamed data.
/// * `checksum` - Checksum algorithm and optional expected digest to verify after streaming.
/// * `cancel` - Atomic cancellation flag polled while reading chunks.
/// * `reporter` - Progress reporter updated with totals, network chunks and the final event.
///
/// # Returns
///
/// `Ok(())` when the file is fully written and verified, otherwise an error for cancellation,
/// HTTP/IO failures, size mismatches or checksum mismatches.
///
/// # Examples
///
/// ```rust,ignore
/// stream_url_to_file(
///     client,
///     url,
///     &part_path,
///     expected_size,
///     ChecksumKind::Sha1(expected_sha1),
///     &cancel,
///     reporter,
/// )?;
/// ```
pub(super) fn stream_url_to_file(
    client: &HttpClient,
    url: &str,
    part: &Path,
    expected_size: Option<u64>,
    checksum: ChecksumKind,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<()> {
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    let mut response = client.get_download(url)?;
    let content_length = response.body().content_length();
    if let Some(total) = content_length
        && expected_size.is_none()
    {
        reporter.add_total(total);
    }
    if let Some(expected) = expected_size
        && let Some(actual) = content_length
        && expected != actual
    {
        return Err(Error::InvalidInput(format!(
            "content length mismatch for {url}: expected {expected}, got {actual}"
        )));
    }
    let mut file = fs::File::create(part)
        .map_err(|err| io_context("cannot create partial download", part, &err))?;
    let mut sha1 = Hasher::sha1();
    let mut sha256 = Hasher::sha256();
    let mut reader = response.body_mut().as_reader();
    let mut buffer = [0u8; 64 * 1024];
    let mut written: u64 = 0;
    loop {
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        let read = reader
            .read(&mut buffer)
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .map_err(|err| io_context("cannot write partial download", part, &err))?;
        sha1.update(&buffer[..read]);
        sha256.update(&buffer[..read]);
        written += read as u64;
        reporter.record_network_chunk(read as u64);
    }
    file.flush()?;
    drop(file);
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;

    if let Some(expected) = expected_size
        && written != expected
    {
        return Err(Error::InvalidInput(format!(
            "size mismatch for {url}: expected {expected}, got {written}"
        )));
    }
    verify_checksum(
        &checksum,
        &sha1.finish(),
        &sha256.finish(),
        url,
    )?;
    reporter.emit(false);
    Ok(())
}
