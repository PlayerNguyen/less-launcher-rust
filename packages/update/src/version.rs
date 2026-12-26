//! Semantic version parsing and ordering for update release tags.

use less_error::{Error, Result};

mod order;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PrereleaseId {
    Numeric(u64),
    Alpha(String),
}

/// Parsed semantic version (`MAJOR.MINOR.PATCH[-PRERELEASE]`).
///
/// A leading `v`/`V` and build metadata (`+...`) are accepted and ignored during comparison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    prerelease: Vec<PrereleaseId>,
}

impl Version {
    /// Parses a version or release tag such as `v1.2.3`, `1.2.3-rc.1`, or `1.2.3+build.5`.
    pub fn parse(raw: &str) -> Result<Self> {
        let trimmed = raw.trim();
        let without_v = trimmed
            .strip_prefix('v')
            .or_else(|| trimmed.strip_prefix('V'))
            .unwrap_or(trimmed);
        let without_build = without_v.split('+').next().unwrap_or(without_v);
        let (core, prerelease) = match without_build.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (without_build, None),
        };
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(invalid(raw));
        }
        Ok(Version {
            major: parse_number(parts[0], raw)?,
            minor: parse_number(parts[1], raw)?,
            patch: parse_number(parts[2], raw)?,
            prerelease: match prerelease {
                None => Vec::new(),
                Some(pre) => parse_prerelease(pre, raw)?,
            },
        })
    }

    /// Returns `true` when this version is strictly newer than `current`.
    pub fn is_newer_than(&self, current: &Version) -> bool {
        self > current
    }

    /// Returns `true` when this is a prerelease version (`1.2.3-rc.1`).
    pub fn is_prerelease(&self) -> bool {
        !self.prerelease.is_empty()
    }
}

fn invalid(raw: &str) -> Error {
    Error::InvalidInput(format!("invalid semantic version: {raw:?}"))
}

fn parse_number(part: &str, raw: &str) -> Result<u64> {
    if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid(raw));
    }
    part.parse::<u64>().map_err(|_| invalid(raw))
}

fn parse_prerelease(pre: &str, raw: &str) -> Result<Vec<PrereleaseId>> {
    if pre.is_empty() {
        return Err(invalid(raw));
    }
    let mut ids = Vec::new();
    for id in pre.split('.') {
        let valid_chars = !id.is_empty()
            && id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
        if !valid_chars {
            return Err(invalid(raw));
        }
        if id.bytes().all(|byte| byte.is_ascii_digit()) {
            match id.parse::<u64>() {
                Ok(number) => ids.push(PrereleaseId::Numeric(number)),
                Err(_) => ids.push(PrereleaseId::Alpha(id.to_string())),
            }
        } else {
            ids.push(PrereleaseId::Alpha(id.to_string()));
        }
    }
    Ok(ids)
}

/// Compares a current app version with a release tag and reports whether an update exists.
pub fn is_update_available(current: &str, latest: &str) -> Result<bool> {
    let current = Version::parse(current)?;
    let latest = Version::parse(latest)?;
    Ok(latest.is_newer_than(&current))
}

#[cfg(test)]
#[path = "test_version.rs"]
mod tests;
