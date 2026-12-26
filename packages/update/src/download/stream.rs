//! Streaming HTTP body copy into a partial file with progress and SHA-256 hashing.

use less_error::{Error, Result};
use less_hasher::{Hasher, matches_hex};
use less_http_client::HttpClient;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::model::ReleaseAsset;

pub(super) fn check_cancelled(cancel: Option<&AtomicBool>) -> Result<()> {
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
        Err(Error::Other("download cancelled".into()))
    } else {
        Ok(())
    }
}

pub(super) fn stream_to_part<F>(
    client: &HttpClient,
    asset: &ReleaseAsset,
    part_path: &Path,
    expected_sha256: Option<&str>,
    cancel: Option<&AtomicBool>,
    on_progress: &mut F,
) -> Result<()>
where
    F: FnMut(u64, Option<u64>),
{
    check_cancelled(cancel)?;
    let mut response = client.get_download(&asset.download_url)?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(Error::Http(format!(
            "GET {} returned HTTP {status}",
            asset.download_url
        )));
    }
    let content_length = response.body().content_length();
    if asset.size > 0
        && let Some(actual) = content_length
        && actual != asset.size
    {
        return Err(Error::InvalidInput(format!(
            "content length mismatch for {}: expected {}, got {actual}",
            asset.name, asset.size
        )));
    }
    let total = content_length.or((asset.size > 0).then_some(asset.size));
    on_progress(0, total);

    let mut file = fs::File::create(part_path)?;
    let mut hasher = Hasher::sha256();
    let mut reader = response.body_mut().as_reader();
    let mut buffer = [0u8; 64 * 1024];
    let mut written: u64 = 0;
    loop {
        check_cancelled(cancel)?;
        let read = reader
            .read(&mut buffer)
            .map_err(|err| Error::Http(format!("GET {}: {err}", asset.name)))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])?;
        hasher.update(&buffer[..read]);
        written += read as u64;
        on_progress(written, total);
    }
    file.flush()?;
    drop(file);
    check_cancelled(cancel)?;

    if asset.size > 0 && written != asset.size {
        return Err(Error::InvalidInput(format!(
            "size mismatch for {}: expected {}, got {written}",
            asset.name, asset.size
        )));
    }
    if let Some(expected) = expected_sha256 {
        let actual = hasher.finish();
        if !matches_hex(&actual, expected) {
            return Err(Error::InvalidInput(format!(
                "SHA-256 mismatch for {}: expected {expected}, got {actual}",
                asset.name
            )));
        }
    }
    Ok(())
}
