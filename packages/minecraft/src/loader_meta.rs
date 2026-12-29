//! Shared helpers for parsing Maven metadata and sorting loader versions.

use std::cmp::Ordering;

use less_error::{Error, Result};

use crate::fabric::validate_version_token;

/// Extracts every `<version>...</version>` entry from a Maven metadata XML document.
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
pub fn sort_newest_first(versions: &mut [String]) {
    versions.sort_by(|a, b| compare_versions(b, a));
}

/// Natural comparison so `21.4.161` sorts after `21.4.99`.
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

fn digit_len(bytes: &[u8]) -> usize {
    bytes.iter().take_while(|b| b.is_ascii_digit()).count()
}

fn numeric_prefix<'a>(left: &'a [u8], right: &'a [u8]) -> (&'a [u8], &'a [u8]) {
    (&left[..digit_len(left)], &right[..digit_len(right)])
}

fn compare_numeric(left: &[u8], right: &[u8]) -> Ordering {
    let left = trim_zeros(left);
    let right = trim_zeros(right);
    left.len()
        .cmp(&right.len())
        .then_with(|| left.cmp(right))
}

fn trim_zeros(mut bytes: &[u8]) -> &[u8] {
    while bytes.len() > 1 && bytes[0] == b'0' {
        bytes = &bytes[1..];
    }
    bytes
}

/// Accepts either a bare loader version or the prefixed form (`mc-loader`).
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
