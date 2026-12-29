//! Forge and NeoForge installation through their official headless installers.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use less_core::{Loader, LogLevel};
use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_minecraft::forge_meta::{self, ForgeRelease};
use less_minecraft::neoforge_meta::{self, NeoForgeRelease};
use less_minecraft::Platform;
use less_paths::AppPaths;

use crate::installer::{self, InstallerSpec};
use crate::model::LaunchEndpoints;
use crate::reporter::Reporter;

pub fn resolve_modded_version(
    client: &HttpClient,
    paths: &AppPaths,
    endpoints: &LaunchEndpoints,
    java: &Path,
    minecraft_version: &str,
    loader: Loader,
    requested_loader: Option<&str>,
    platform: &Platform,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<less_minecraft::ResolvedVersion> {
    let spec = match loader {
        Loader::Forge => {
            let release = resolve_forge_release(
                client,
                endpoints,
                minecraft_version,
                requested_loader,
            )?;
            reporter.log(
                LogLevel::Info,
                format!("[Forge] Installing Forge {}...", release.loader_version),
            );
            InstallerSpec {
                loader: Loader::Forge,
                cache_name: format!("{}.jar", release.version_id),
                version_id: release.version_id,
                installer_url: release.installer_url,
            }
        }
        Loader::NeoForge => {
            let release = resolve_neoforge_release(
                client,
                endpoints,
                minecraft_version,
                requested_loader,
            )?;
            reporter.log(
                LogLevel::Info,
                format!("[NeoForge] Installing NeoForge {}...", release.loader_version),
            );
            InstallerSpec {
                loader: Loader::NeoForge,
                cache_name: format!("{}.jar", release.version_id),
                version_id: release.version_id,
                installer_url: release.installer_url,
            }
        }
        other => {
            return Err(Error::Unsupported(format!(
                "{other} does not use the modded installer flow"
            )));
        }
    };
    installer::install_and_resolve(
        client,
        paths,
        &spec,
        java,
        &endpoints.manifest_url,
        platform,
        cancel,
        reporter,
    )
}

fn resolve_forge_release(
    client: &HttpClient,
    endpoints: &LaunchEndpoints,
    minecraft_version: &str,
    requested: Option<&str>,
) -> Result<ForgeRelease> {
    let base = &endpoints.forge_maven_base_url;
    let loader = if requested.map(str::trim).is_some_and(|v| !v.is_empty()) {
        forge_meta::select_loader(&[], minecraft_version, requested)?
    } else {
        let xml = client.get_text(&forge_meta::metadata_url(base))?;
        let versions = forge_meta::parse_loader_versions(&xml, minecraft_version)?;
        forge_meta::select_loader(&versions, minecraft_version, None)?
    };
    forge_meta::release(base, minecraft_version, &loader)
}

fn resolve_neoforge_release(
    client: &HttpClient,
    endpoints: &LaunchEndpoints,
    minecraft_version: &str,
    requested: Option<&str>,
) -> Result<NeoForgeRelease> {
    let base = &endpoints.neoforge_maven_base_url;
    let loader = if requested.map(str::trim).is_some_and(|v| !v.is_empty()) {
        neoforge_meta::select_loader(&[], minecraft_version, requested)?
    } else {
        let xml = client.get_text(&neoforge_meta::metadata_url(base, minecraft_version))?;
        let versions = neoforge_meta::parse_loader_versions(&xml, minecraft_version)?;
        neoforge_meta::select_loader(&versions, minecraft_version, None)?
    };
    neoforge_meta::release(base, minecraft_version, &loader)
}

#[cfg(test)]
#[path = "test_modded.rs"]
mod tests;
