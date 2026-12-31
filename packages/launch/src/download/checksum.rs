use less_error::{Error, Result};
use less_hasher::matches_hex;

pub(super) enum ChecksumKind {
    Sha1(Option<String>),
    Sha256(Option<String>),
}

/// Verifies downloaded file hashes against an optional expected checksum.
///
/// # Arguments
///
/// * `kind` - Checksum algorithm and optional expected hex digest.
/// * `actual_sha1` - SHA-1 digest computed for the downloaded file.
/// * `actual_sha256` - SHA-256 digest computed for the downloaded file.
/// * `url` - Source URL included in mismatch error messages.
///
/// # Returns
///
/// `Ok(())` when the checksum matches or no expected value is set, otherwise an
/// [`Error::InvalidInput`] describing the mismatch.
///
/// # Examples
///
/// ```rust,ignore
/// verify_checksum(&ChecksumKind::Sha1(expected), &sha1, &sha256, url)?;
/// ```
pub(super) fn verify_checksum(
    kind: &ChecksumKind,
    actual_sha1: &str,
    actual_sha256: &str,
    url: &str,
) -> Result<()> {
    match kind {
        ChecksumKind::Sha1(Some(expected)) if !expected.trim().is_empty() => {
            if !matches_hex(actual_sha1, expected) {
                return Err(Error::InvalidInput(format!(
                    "sha1 mismatch for {url}: expected {expected}, got {actual_sha1}"
                )));
            }
        }
        ChecksumKind::Sha256(Some(expected)) if !expected.trim().is_empty() => {
            if !matches_hex(actual_sha256, expected) {
                return Err(Error::InvalidInput(format!(
                    "sha256 mismatch for {url}: expected {expected}, got {actual_sha256}"
                )));
            }
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
#[path = "test_checksum.rs"]
mod tests;
