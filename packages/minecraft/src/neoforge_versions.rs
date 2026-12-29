//! NeoForge version prefix mapping and metadata parsing.

use less_error::{Error, Result};

use crate::fabric::validate_version_token;
use crate::loader_meta::{ensure_versions, parse_maven_versions};

/// Maps a Minecraft version to the NeoForge version prefix (`1.21.4` -> `21.4.`).
pub fn loader_prefix(minecraft_version: &str) -> Option<String> {
    match minecraft_version {
        "1.20.1" => None,
        "1.20.2" => Some("20.2.".to_string()),
        "1.20.3" | "1.20.4" => Some("20.4.".to_string()),
        "1.20.5" | "1.20.6" => Some("20.6.".to_string()),
        version if version.starts_with("1.") => {
            let rest = &version[2..];
            if rest.split('.').count() == 1 {
                Some(format!("{rest}.0."))
            } else {
                Some(format!("{rest}."))
            }
        }
        version if version.split('.').count() >= 3 => Some(format!("{version}.")),
        _ => None,
    }
}

/// Parses NeoForge versions for `minecraft_version`, newest stable releases first.
pub fn parse_loader_versions(xml: &str, minecraft_version: &str) -> Result<Vec<String>> {
    validate_version_token(minecraft_version, "Minecraft version")?;
    let legacy = crate::neoforge_meta::is_legacy(minecraft_version);
    let prefix = if legacy {
        format!("{minecraft_version}-")
    } else {
        loader_prefix(minecraft_version).ok_or_else(|| {
            Error::NotFound(format!(
                "NeoForge versions for Minecraft {minecraft_version}"
            ))
        })?
    };
    let all: Vec<String> = parse_maven_versions(xml)
        .into_iter()
        .filter_map(|version| {
            if legacy {
                version.strip_prefix(&prefix).map(str::to_string)
            } else {
                version.starts_with(&prefix).then_some(version)
            }
        })
        .filter(|version| !version.is_empty())
        .collect();
    let mut stable: Vec<String> = all
        .iter()
        .filter(|version| !version.contains('-') && !version.contains('+'))
        .cloned()
        .collect();
    if stable.is_empty() {
        stable = all;
    }
    ensure_versions(
        stable,
        &format!("NeoForge versions for Minecraft {minecraft_version}"),
    )
}
