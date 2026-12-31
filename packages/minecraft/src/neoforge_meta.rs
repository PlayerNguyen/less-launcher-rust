//! NeoForge Maven metadata, version selection and installer URLs.

use less_error::{Error, Result};

use crate::fabric::validate_version_token;
use crate::loader_meta::normalize_loader_version;

/// Official NeoForge Maven repository base URL.
pub const NEOFORGE_MAVEN_BASE_URL: &str = "https://maven.neoforged.net/releases";

/// Resolved NeoForge release coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeoForgeRelease {
    /// Selected NeoForge loader version.
    pub loader_version: String,
    /// Installed version id written by the installer.
    pub version_id: String,
    /// Download URL of the NeoForge installer jar.
    pub installer_url: String,
    /// Whether the legacy `net.neoforged:forge` layout is used.
    pub legacy: bool,
}

/// NeoForge 1.20.1 still uses the legacy `net.neoforged:forge` artifact layout.
///
/// # Arguments
///
/// * `minecraft_version` - Minecraft version string, such as `1.20.1` or `1.21.4`.
///
/// # Returns
///
/// `true` when the version uses the legacy `net.neoforged:forge` layout, otherwise `false`.
///
/// # Examples
///
/// ```rust,ignore
/// assert!(is_legacy("1.20.1"));
/// ```
pub fn is_legacy(minecraft_version: &str) -> bool {
    minecraft_version == "1.20.1"
}

/// URL of the NeoForge Maven metadata XML for `minecraft_version`.
///
/// # Arguments
///
/// * `base_url` - Base Maven repository URL, with or without a trailing slash.
/// * `minecraft_version` - Minecraft version used to choose the forge or neoforge artifact.
///
/// # Returns
///
/// The full URL of `maven-metadata.xml` for the selected NeoForge artifact.
///
/// # Examples
///
/// ```rust,ignore
/// let url = metadata_url(NEOFORGE_MAVEN_BASE_URL, "1.21.4");
/// ```
pub fn metadata_url(base_url: &str, minecraft_version: &str) -> String {
    let artifact = if is_legacy(minecraft_version) {
        "forge"
    } else {
        "neoforge"
    };
    format!(
        "{}/net/neoforged/{artifact}/maven-metadata.xml",
        base_url.trim_end_matches('/')
    )
}

pub use crate::neoforge_versions::{loader_prefix, parse_loader_versions};

/// Selects an explicit NeoForge loader or the newest available one when omitted.
///
/// # Arguments
///
/// * `versions` - Available NeoForge versions sorted newest first.
/// * `minecraft_version` - Minecraft version used to normalize legacy prefixed requests.
/// * `requested` - Optional user-requested loader version, which may include a legacy prefix.
///
/// # Returns
///
/// The normalized requested loader version, the newest available version when omitted, or
/// [`Error::NotFound`] when no versions are available.
///
/// # Examples
///
/// ```rust,ignore
/// let loader = select_loader(&versions, "1.21.4", None)?;
/// ```
pub fn select_loader(
    versions: &[String],
    minecraft_version: &str,
    requested: Option<&str>,
) -> Result<String> {
    if let Some(requested) = requested.map(str::trim).filter(|value| !value.is_empty()) {
        let prefix = format!("{minecraft_version}-");
        let prefixes: &[&str] = if is_legacy(minecraft_version) {
            &[prefix.as_str()]
        } else {
            &[]
        };
        return normalize_loader_version(requested, prefixes);
    }
    versions
        .first()
        .cloned()
        .ok_or_else(|| Error::NotFound("NeoForge loader version".to_string()))
}

/// Builds the version id and installer URL for a NeoForge release.
///
/// # Arguments
///
/// * `base_url` - Base Maven repository URL used to construct the installer URL.
/// * `minecraft_version` - Minecraft version that determines legacy versus modern layout.
/// * `loader_version` - NeoForge loader version, optionally prefixed for legacy versions.
///
/// # Returns
///
/// A [`NeoForgeRelease`] with normalized loader version, version id, installer URL, and legacy flag.
///
/// # Examples
///
/// ```rust,ignore
/// let release = release(NEOFORGE_MAVEN_BASE_URL, "1.21.4", "21.4.161")?;
/// ```
pub fn release(
    base_url: &str,
    minecraft_version: &str,
    loader_version: &str,
) -> Result<NeoForgeRelease> {
    validate_version_token(minecraft_version, "Minecraft version")?;
    let legacy = is_legacy(minecraft_version);
    let prefix = format!("{minecraft_version}-");
    let prefixes: &[&str] = if legacy {
        &[prefix.as_str()]
    } else {
        &[]
    };
    let loader_version = normalize_loader_version(loader_version, prefixes)?;
    let base = base_url.trim_end_matches('/');
    if legacy {
        let combined = format!("{minecraft_version}-{loader_version}");
        Ok(NeoForgeRelease {
            version_id: format!("{minecraft_version}-forge-{loader_version}"),
            installer_url: format!(
                "{base}/net/neoforged/forge/{combined}/forge-{combined}-installer.jar"
            ),
            loader_version,
            legacy: true,
        })
    } else {
        Ok(NeoForgeRelease {
            version_id: format!("neoforge-{loader_version}"),
            installer_url: format!(
                "{base}/net/neoforged/neoforge/{loader_version}/neoforge-{loader_version}-installer.jar"
            ),
            loader_version,
            legacy: false,
        })
    }
}

#[cfg(test)]
#[path = "test_neoforge_meta.rs"]
mod tests;
