//! Shared helpers for parsing Maven metadata and sorting loader versions.

use std::cmp::Ordering;

use less_error::{Error, Result};

use crate::fabric::validate_version_token;

/// Extracts every `<version>...</version>` entry from a Maven metadata XML document.
///
/// # Arguments
///
/// * `xml` - Maven metadata XML document text containing `<version>` elements.
///
/// # Returns
///
/// The trimmed non-empty version strings in document order.
///
/// # Examples
///
/// ```rust,ignore
/// let versions = parse_maven_versions("<metadata><version>1.0</version></metadata>");
/// ```
pub fn parse_maven_versions(xml: &str) -> Vec<String> {
    let mut versions = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<version>") {
        rest = &rest[start + "<version>".len()..];
        let Some(end) = rest.find("</version>") else {
            break;
        };
        let version = rest[..end].trim();
        if !version.is_empty() {
            versions.push(version.to_string());
        }
        rest = &rest[end + "</version>".len()..];
    }
    versions
}

/// Sorts version strings newest first using natural numeric ordering.
///
/// # Arguments
///
/// * `versions` - Slice of version strings to sort in place.
///
/// # Returns
///
/// Nothing is returned; the slice is reordered from newest to oldest.
///
/// # Examples
///
/// ```rust,ignore
/// sort_newest_first(&mut versions);
/// ```
pub fn sort_newest_first(versions: &mut [String]) {
    versions.sort_by(|a, b| compare_versions(b, a));
}

/// Natural comparison so `21.4.161` sorts after `21.4.99`.
///
/// # Arguments
///
/// * `a` - First version string to compare.
/// * `b` - Second version string to compare.
///
/// # Returns
///
/// The ordering of `a` relative to `b`, treating digit runs as numeric values.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(compare_versions("21.4.161", "21.4.99"), Ordering::Greater);
/// ```
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    let mut left = a.as_bytes();
    let mut right = b.as_bytes();
    loop {
        match (left.first(), right.first()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let (lx, rx) = numeric_prefix(left, right);
                let order = compare_numeric(lx, rx);
                if order != Ordering::Equal {
                    return order;
                }
                left = &left[digit_len(left)..];
                right = &right[digit_len(right)..];
            }
            (Some(x), Some(y)) => {
                let order = x.cmp(y);
                if order != Ordering::Equal {
                    return order;
                }
                left = &left[1..];
                right = &right[1..];
            }
        }
    }
}

/// Counts how many leading ASCII digits a byte slice begins with.
///
/// # Arguments
///
/// * `bytes` - Byte slice to inspect from the start.
///
/// # Returns
///
/// The number of consecutive leading ASCII digit bytes.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(digit_len(b"123abc"), 3);
/// ```
fn digit_len(bytes: &[u8]) -> usize {
    bytes.iter().take_while(|b| b.is_ascii_digit()).count()
}

/// Splits the leading numeric prefixes from two byte slices.
///
/// # Arguments
///
/// * `left` - Left byte slice whose leading digit run is extracted.
/// * `right` - Right byte slice whose leading digit run is extracted.
///
/// # Returns
///
/// A pair of slices containing only the leading ASCII digit runs of `left` and `right`.
///
/// # Examples
///
/// ```rust,ignore
/// let (left, right) = numeric_prefix(b"161a", b"99b");
/// ```
fn numeric_prefix<'a>(left: &'a [u8], right: &'a [u8]) -> (&'a [u8], &'a [u8]) {
    (&left[..digit_len(left)], &right[..digit_len(right)])
}

/// Compares two ASCII digit runs by numeric value without parsing integers.
///
/// # Arguments
///
/// * `left` - Left digit-run byte slice.
/// * `right` - Right digit-run byte slice.
///
/// # Returns
///
/// The numeric ordering of the two digit runs, ignoring leading zeros.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(compare_numeric(b"161", b"99"), Ordering::Greater);
/// ```
fn compare_numeric(left: &[u8], right: &[u8]) -> Ordering {
    let left = trim_zeros(left);
    let right = trim_zeros(right);
    left.len()
        .cmp(&right.len())
        .then_with(|| left.cmp(right))
}

/// Removes leading `0` bytes while keeping at least one byte of the slice.
///
/// # Arguments
///
/// * `bytes` - Digit-run byte slice to normalize.
///
/// # Returns
///
/// A sub-slice without leading zeros, or a single `0` byte when all digits are zero.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(trim_zeros(b"0012"), b"12");
/// ```
fn trim_zeros(mut bytes: &[u8]) -> &[u8] {
    while bytes.len() > 1 && bytes[0] == b'0' {
        bytes = &bytes[1..];
    }
    bytes
}

/// Accepts either a bare loader version or the prefixed form (`mc-loader`).
///
/// # Arguments
///
/// * `requested` - User-requested loader version, possibly prefixed with the Minecraft version.
/// * `prefixes` - Prefix strings stripped from `requested` when matched.
///
/// # Returns
///
/// The trimmed loader version without a matched prefix, validated as a version token.
///
/// # Examples
///
/// ```rust,ignore
/// let version = normalize_loader_version("1.20.1-47.2.0", &["1.20.1-"])?;
/// ```
pub fn normalize_loader_version(requested: &str, prefixes: &[&str]) -> Result<String> {
    let mut value = requested.trim();
    for prefix in prefixes {
        if let Some(rest) = value.strip_prefix(prefix) {
            value = rest;
            break;
        }
    }
    validate_version_token(value, "loader version")?;
    Ok(value.to_string())
}

/// Returns an error when a metadata document has no usable loader versions.
///
/// # Arguments
///
/// * `versions` - Candidate loader version strings extracted from metadata.
/// * `what` - Human-readable label used in the not-found error message.
///
/// # Returns
///
/// The versions sorted newest first, or [`Error::NotFound`] when the list is empty.
///
/// # Examples
///
/// ```rust,ignore
/// let versions = ensure_versions(versions, "NeoForge loader versions")?;
/// ```
pub fn ensure_versions(mut versions: Vec<String>, what: &str) -> Result<Vec<String>> {
    if versions.is_empty() {
        return Err(Error::NotFound(what.to_string()));
    }
    sort_newest_first(&mut versions);
    Ok(versions)
}

#[cfg(test)]
#[path = "test_loader_meta.rs"]
mod tests;
