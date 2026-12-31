//! Forge Maven metadata, version selection and installer URLs.

use less_error::{Error, Result};

use crate::fabric::validate_version_token;
use crate::loader_meta::{ensure_versions, normalize_loader_version, parse_maven_versions};

/// Official Forge Maven repository base URL.
pub const FORGE_MAVEN_BASE_URL: &str = "https://maven.minecraftforge.net";
const FORGE_METADATA_PATH: &str = "/net/minecraftforge/forge/maven-metadata.xml";

/// Resolved Forge release coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForgeRelease {
    /// Selected Forge loader version.
    pub loader_version: String,
    /// Installed version id written by the installer.
    pub version_id: String,
    /// Download URL of the Forge installer jar.
    pub installer_url: String,
}

/// URL of the Forge Maven metadata XML.
///
/// # Arguments
///
/// * `base_url` - Forge Maven repository base URL; trailing slashes are ignored.
///
/// # Returns
///
/// The full URL string of the Forge Maven metadata XML document.
///
/// # Examples
///
/// ```rust,ignore
/// let url = metadata_url(FORGE_MAVEN_BASE_URL);
/// ```
pub fn metadata_url(base_url: &str) -> String {
    format!("{}{FORGE_METADATA_PATH}", base_url.trim_end_matches('/'))
}

/// Parses Forge loader versions for `minecraft_version`, newest first.
///
/// # Arguments
///
/// * `xml` - Forge Maven `maven-metadata.xml` contents.
/// * `minecraft_version` - Minecraft version whose loader versions should be extracted.
///
/// # Returns
///
/// A `Result` containing the matching loader versions newest first, or an error when the version token is invalid or no versions are found.
///
/// # Examples
///
/// ```rust,ignore
/// let versions = parse_loader_versions(&xml, "1.21.1")?;
/// ```
pub fn parse_loader_versions(xml: &str, minecraft_version: &str) -> Result<Vec<String>> {
    validate_version_token(minecraft_version, "Minecraft version")?;
    let prefix = format!("{minecraft_version}-");
    let versions = parse_maven_versions(xml)
        .into_iter()
        .filter_map(|version| version.strip_prefix(&prefix).map(str::to_string))
        .filter(|version| !version.is_empty())
        .collect();
    ensure_versions(versions, &format!("Forge versions for Minecraft {minecraft_version}"))
}

/// Selects an explicit Forge loader or the newest available one when omitted.
///
/// # Arguments
///
/// * `versions` - Available loader versions ordered newest first.
/// * `minecraft_version` - Minecraft version used to normalize an explicit loader version.
/// * `requested` - Optional requested loader version; falls back to the first available entry when absent or blank.
///
/// # Returns
///
/// A `Result` containing the selected normalized loader version, or an error when no version is available or the requested one is invalid.
///
/// # Examples
///
/// ```rust,ignore
/// let version = select_loader(&versions, "1.21.1", Some("47.2.0"))?;
/// ```
pub fn select_loader(
    versions: &[String],
    minecraft_version: &str,
    requested: Option<&str>,
) -> Result<String> {
    if let Some(requested) = requested.map(str::trim).filter(|value| !value.is_empty()) {
        let prefix = format!("{minecraft_version}-");
        return normalize_loader_version(requested, &[&prefix]);
    }
    versions
        .first()
        .cloned()
        .ok_or_else(|| Error::NotFound("Forge loader version".to_string()))
}

/// Builds the version id and installer URL for a Forge release.
///
/// # Arguments
///
/// * `base_url` - Forge Maven repository base URL; trailing slashes are ignored.
/// * `minecraft_version` - Minecraft version of the release.
/// * `loader_version` - Forge loader version, optionally including the Minecraft version prefix.
///
/// # Returns
///
/// A `Result` containing the resolved [`ForgeRelease`], or an error when the versions are invalid.
///
/// # Examples
///
/// ```rust,ignore
/// let release = release(FORGE_MAVEN_BASE_URL, "1.21.1", "47.2.0")?;
/// ```
pub fn release(
    base_url: &str,
    minecraft_version: &str,
    loader_version: &str,
) -> Result<ForgeRelease> {
    validate_version_token(minecraft_version, "Minecraft version")?;
    let loader_version = normalize_loader_version(
        loader_version,
        &[&format!("{minecraft_version}-")],
    )?;
    let combined = format!("{minecraft_version}-{loader_version}");
    let base = base_url.trim_end_matches('/');
    Ok(ForgeRelease {
        version_id: format!("{minecraft_version}-forge-{loader_version}"),
        installer_url: format!(
            "{base}/net/minecraftforge/forge/{combined}/forge-{combined}-installer.jar"
        ),
        loader_version,
    })
}

#[cfg(test)]
#[path = "test_forge_meta.rs"]
mod tests;
