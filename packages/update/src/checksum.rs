//! Parsing and lookup for `SHA256SUMS.txt` files.

use std::collections::BTreeMap;

use less_error::{Error, Result};

/// Returns `true` when `value` is a 64-character hexadecimal SHA-256 digest.
///
/// # Arguments
///
/// * `value` - Candidate digest text to validate.
///
/// # Returns
///
/// `true` when `value` has length 64 and contains only ASCII hexadecimal digits.
///
/// # Examples
///
/// ```rust,ignore
/// assert!(is_sha256_hex(&"a".repeat(64)));
/// ```
pub fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Parses `sha256sum`-style lines (`<hex>  <file>` or `<hex> *<file>`) into a file→digest map.
///
/// Malformed lines and comments are ignored. Digests are lowercased.
///
/// # Arguments
///
/// * `text` - Contents of a `SHA256SUMS.txt` manifest.
///
/// # Returns
///
/// A sorted map from asset file name to lowercase SHA-256 digest.
///
/// # Examples
///
/// ```rust,ignore
/// let checksums = parse_checksums("abc123  file.zip\n");
/// ```
pub fn parse_checksums(text: &str) -> BTreeMap<String, String> {
    let mut checksums = BTreeMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(digest) = parts.next() else {
            continue;
        };
        let Some(file) = parts.next() else {
            continue;
        };
        let digest = digest.to_ascii_lowercase();
        let file = file.trim_start_matches('*');
        if is_sha256_hex(&digest) && !file.is_empty() {
            checksums.insert(file.to_string(), digest);
        }
    }
    checksums
}

/// Looks up the expected SHA-256 digest for `asset_name` in a checksum manifest.
///
/// # Arguments
///
/// * `text` - Contents of a `SHA256SUMS.txt` manifest.
/// * `asset_name` - Asset file name to look up.
///
/// # Returns
///
/// The matching lowercase SHA-256 digest, or `Error::NotFound` when absent.
///
/// # Examples
///
/// ```rust,ignore
/// let digest = checksum_for(manifest, "less-launcher-windows-x64.zip")?;
/// ```
pub fn checksum_for(text: &str, asset_name: &str) -> Result<String> {
    parse_checksums(text)
        .remove(asset_name)
        .ok_or_else(|| Error::NotFound(format!("no SHA-256 checksum for {asset_name}")))
}

#[cfg(test)]
#[path = "test_checksum.rs"]
mod tests;
