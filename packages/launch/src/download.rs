//! Streaming HTTP downloads with SHA-1/SHA-256 verification, cancellation and progress.
//!
//! Partial downloads always live under `<root>/cache/tmp` and are renamed into place only after
//! size/hash verification. Existing cached files are verified as cache hits: they count toward
//! completed bytes but never toward measured network speed.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use less_error::{Error, Result};
use less_minecraft::DownloadTask;
use sha1::{Digest, Sha1};
use sha2::Sha256;

use crate::error::{check_cancelled, io_context};
use crate::model::LaunchStage;
use crate::paths::{AppPaths, safe_join};
use crate::reporter::Reporter;

/// Timeout for small metadata calls.
const METADATA_TIMEOUT: Duration = Duration::from_secs(60);
/// Overall timeout for large downloads.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// Blocking HTTP client shared by launch workers. Never use from the UI thread.
#[derive(Clone)]
pub struct HttpClient {
    metadata_agent: ureq::Agent,
    download_agent: ureq::Agent,
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClient {
    pub fn new() -> Self {
        let metadata_agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(METADATA_TIMEOUT))
            .timeout_connect(Some(Duration::from_secs(15)))
            .http_status_as_error(false)
            .build()
            .into();
        let download_agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(DOWNLOAD_TIMEOUT))
            .timeout_connect(Some(Duration::from_secs(15)))
            .build()
            .into();
        HttpClient {
            metadata_agent,
            download_agent,
        }
    }

    /// Fetches a small text/JSON document, failing on non-2xx status.
    pub fn get_text(&self, url: &str) -> Result<String> {
        let mut response = self
            .metadata_agent
            .get(url)
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
        read_success_body(&mut response, url)
    }

    /// Fetches JSON and verifies an optional SHA1/size against the raw body bytes.
    pub fn get_json_verified<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        expected_sha1: Option<&str>,
        expected_size: Option<u64>,
    ) -> Result<T> {
        let body = self.get_text(url)?;
        let bytes = body.as_bytes();
        if let Some(size) = expected_size
            && bytes.len() as u64 != size
        {
            return Err(Error::InvalidInput(format!(
                "size mismatch for {url}: expected {size}, got {}",
                bytes.len()
            )));
        }
        if let Some(expected) = expected_sha1
            && !expected.trim().is_empty()
        {
            let actual = sha1_bytes(bytes);
            if !actual.eq_ignore_ascii_case(expected) {
                return Err(Error::InvalidInput(format!(
                    "sha1 mismatch for {url}: expected {expected}, got {actual}"
                )));
            }
        }
        Ok(serde_json::from_str(&body)?)
    }

    pub fn post_form(&self, url: &str, form: &[(&str, &str)]) -> Result<String> {
        let mut response = self
            .metadata_agent
            .post(url)
            .send_form(form.iter().copied())
            .map_err(|err| Error::Http(format!("POST {url}: {err}")))?;
        read_success_body(&mut response, url)
    }

    /// POST form and return the status code and body regardless of HTTP error status.
    pub fn post_form_status(
        &self,
        url: &str,
        form: &[(&str, &str)],
    ) -> Result<(u16, String)> {
        let mut response = self
            .metadata_agent
            .post(url)
            .send_form(form.iter().copied())
            .map_err(|err| Error::Http(format!("POST {url}: {err}")))?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|err| Error::Http(format!("POST {url}: {err}")))?;
        Ok((status, body))
    }

    pub fn post_json(
        &self,
        url: &str,
        body: &serde_json::Value,
        headers: &[(&str, &str)],
    ) -> Result<String> {
        let mut request = self
            .metadata_agent
            .post(url)
            .header("Content-Type", "application/json");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let mut response = request
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .map_err(|err| Error::Http(format!("POST {url}: {err}")))?;
        read_success_body(&mut response, url)
    }

    pub fn get_json_with_bearer<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        token: &str,
    ) -> Result<T> {
        let mut response = self
            .metadata_agent
            .get(url)
            .header("Authorization", &format!("Bearer {token}"))
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
        let body = read_success_body(&mut response, url)?;
        Ok(serde_json::from_str(&body)?)
    }
}

fn read_success_body(response: &mut ureq::http::Response<ureq::Body>, url: &str) -> Result<String> {
    let status = response.status().as_u16();
    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
    if !(200..300).contains(&status) {
        return Err(Error::Http(format!("{url} returned HTTP {status}: {body}")));
    }
    Ok(body)
}

/// Hex-encoded SHA-1 digest.
pub fn sha1_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(bytes);
    hex(&hasher.finalize())
}

/// Hex-encoded SHA-256 digest.
pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex(&hasher.finalize())
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Computes the SHA-1 of a file, checking cancellation and emitting throttled progress between
/// chunks so large verifications show the `Verifying` stage in the UI.
pub fn sha1_file(
    path: &Path,
    cancel: &AtomicBool,
    reporter: Option<&mut Reporter>,
) -> Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha1::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut reporter = reporter;
    loop {
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        if let Some(reporter) = reporter.as_deref_mut() {
            reporter.emit(false);
        }
    }
    Ok(hex(&hasher.finalize()))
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
                        actual.eq_ignore_ascii_case(expected)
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
    reporter.ensure_parent_path(&target)?;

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

enum ChecksumKind {
    Sha1(Option<String>),
    Sha256(Option<String>),
}

fn verify_checksum(
    kind: &ChecksumKind,
    actual_sha1: &str,
    actual_sha256: &str,
    url: &str,
) -> Result<()> {
    match kind {
        ChecksumKind::Sha1(Some(expected)) if !expected.trim().is_empty() => {
            if !actual_sha1.eq_ignore_ascii_case(expected) {
                return Err(Error::InvalidInput(format!(
                    "sha1 mismatch for {url}: expected {expected}, got {actual_sha1}"
                )));
            }
        }
        ChecksumKind::Sha256(Some(expected)) if !expected.trim().is_empty() => {
            if !actual_sha256.eq_ignore_ascii_case(expected) {
                return Err(Error::InvalidInput(format!(
                    "sha256 mismatch for {url}: expected {expected}, got {actual_sha256}"
                )));
            }
        }
        _ => {}
    }
    Ok(())
}

fn stream_url_to_file(
    client: &HttpClient,
    url: &str,
    part: &Path,
    expected_size: Option<u64>,
    checksum: ChecksumKind,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<()> {
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    let mut response = client
        .download_agent
        .get(url)
        .call()
        .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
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
    let mut sha1 = Sha1::new();
    let mut sha256 = Sha256::new();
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
        &hex(&sha1.finalize()),
        &hex(&sha256.finalize()),
        url,
    )?;
    reporter.emit(false);
    Ok(())
}

impl Reporter {
    fn ensure_parent_path(&self, target: &Path) -> Result<()> {
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| io_context("cannot create directory", parent, &err))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_and_sha256_match_known_vectors() {
        assert_eq!(
            sha1_bytes(b"abc"),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn verification_rejects_bad_checksums() {
        let err = validate_sha1("https://example.invalid/a", "aaa", "bbb").unwrap_err();
        assert!(err.to_string().contains("sha1 mismatch"));
        assert!(validate_sha1("https://example.invalid/a", "AAA", "aAa").is_ok());
    }

    fn validate_sha1(url: &str, expected: &str, actual: &str) -> Result<()> {
        verify_checksum(
            &ChecksumKind::Sha1(Some(expected.to_string())),
            actual,
            "",
            url,
        )
    }
}
