//! Verified resource file downloads into instance folders.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use less_error::{Error, Result};
use less_hasher::{Hasher, matches_hex};
use less_http_client::HttpClient;

use crate::ResourceFile;

/// Downloads and verifies a resource file into a destination directory.
/// # Arguments
/// * `client` - Shared HTTP client.
/// * `file` - Resource file metadata.
/// * `dest_dir` - Destination directory for the downloaded file.
/// # Returns
/// The path of the verified file written into the destination.
/// # Examples
/// ```rust,ignore
/// let _ = download_resource_file(client, file, dest_dir);
/// ```
pub fn download_resource_file(
    client: &HttpClient,
    file: &ResourceFile,
    dest_dir: &Path,
) -> Result<PathBuf> {
    if !is_safe_filename(&file.filename) {
        return Err(Error::InvalidInput(format!(
            "unsafe resource filename: {:?}",
            file.filename
        )));
    }
    fs::create_dir_all(dest_dir)?;
    let target = dest_dir.join(&file.filename);
    let part = dest_dir.join(format!("{}.part", file.filename));
    let _ = fs::remove_file(&part);
    let result = (|| -> Result<()> {
        let mut response = client.get_download(&file.url)?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(Error::Http(format!(
                "{} returned HTTP {status}",
                file.url
            )));
        }
        let mut out = fs::File::create(&part)?;
        let mut sha1 = Hasher::sha1();
        let mut reader = response.body_mut().as_reader();
        let mut buffer = [0u8; 64 * 1024];
        let mut written = 0u64;
        loop {
            let read = reader
                .read(&mut buffer)
                .map_err(|err| Error::Http(format!("GET {}: {err}", file.url)))?;
            if read == 0 {
                break;
            }
            out.write_all(&buffer[..read])?;
            sha1.update(&buffer[..read]);
            written += read as u64;
        }
        out.flush()?;
        drop(out);
        if file.size > 0 && written != file.size {
            return Err(Error::InvalidInput(format!(
                "size mismatch for {}: expected {}, got {written}",
                file.url, file.size
            )));
        }
        let actual = sha1.finish();
        if let Some(expected) = file.sha1.as_deref().filter(|value| !value.trim().is_empty())
            && !matches_hex(&actual, expected)
        {
            return Err(Error::InvalidInput(format!(
                "sha1 mismatch for {}: expected {expected}, got {actual}",
                file.url
            )));
        }
        Ok(())
    })();
    match result {
        Ok(()) => {
            if target.exists() {
                let _ = fs::remove_file(&target);
            }
            fs::rename(&part, &target)?;
            Ok(target)
        }
        Err(error) => {
            let _ = fs::remove_file(&part);
            Err(error)
        }
    }
}

/// Checks that a resource filename cannot escape the target directory.
/// # Arguments
/// * `name` - Resource name.
/// # Returns
/// `true` for a simple non-empty filename without path separators.
/// # Examples
/// ```rust,ignore
/// let _ = is_safe_filename(name);
/// ```
fn is_safe_filename(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
}
