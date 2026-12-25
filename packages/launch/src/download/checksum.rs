use less_error::{Error, Result};
use less_hasher::matches_hex;

pub(super) enum ChecksumKind {
    Sha1(Option<String>),
    Sha256(Option<String>),
}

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
