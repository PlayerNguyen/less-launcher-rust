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
pub fn metadata_url(base_url: &str) -> String {
    format!("{}{FORGE_METADATA_PATH}", base_url.trim_end_matches('/'))
}

/// Parses Forge loader versions for `minecraft_version`, newest first.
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
