//! Modrinth project version lookup for installing compatible files.

use std::path::{Path, PathBuf};

use less_error::{Error, Result};

use crate::ProjectVersion;

use super::encode::encode_component;
use super::raw::RawVersion;
use super::{ModrinthClient, user_agent};

impl ModrinthClient {
/// Fetches project versions optionally filtered by loader and game version.
/// # Arguments
/// * `project_id` - Resource project identifier.
/// * `loader` - Mod loader filter, when applicable.
/// * `game_version` - Minecraft version filter, when applicable.
/// # Returns
/// Versions sorted newest first by publish date.
/// # Examples
/// ```rust,ignore
/// let _ = value.fetch_versions(/* value */, /* value */, /* value */);
/// ```
    pub fn fetch_versions(
        &self,
        project_id: &str,
        loader: Option<&str>,
        game_version: Option<&str>,
    ) -> Result<Vec<ProjectVersion>> {
        let url = self.versions_url(project_id, loader, game_version)?;
        let body = self.client().get_text_with_headers(
            &url,
            &[("User-Agent", user_agent()), ("Accept", "application/json")],
        )?;
        let raw: Vec<RawVersion> = serde_json::from_str(&body)?;
        let mut versions: Vec<ProjectVersion> = raw.into_iter().map(Into::into).collect();
        versions.sort_by(|left, right| right.date_published.cmp(&left.date_published));
        Ok(versions)
    }

/// Fetches the newest version matching the loader and game version filters.
/// # Arguments
/// * `project_id` - Resource project identifier.
/// * `loader` - Mod loader filter, when applicable.
/// * `game_version` - Minecraft version filter, when applicable.
/// # Returns
/// A compatible `ProjectVersion` or a not-found error.
/// # Examples
/// ```rust,ignore
/// let _ = value.latest_compatible_version(/* value */, /* value */, /* value */);
/// ```
    pub fn latest_compatible_version(
        &self,
        project_id: &str,
        loader: Option<&str>,
        game_version: Option<&str>,
    ) -> Result<ProjectVersion> {
        let mut versions = self.fetch_versions(project_id, loader, game_version)?;
        if versions.is_empty() {
            return Err(Error::NotFound(format!(
                "compatible version for project {project_id}"
            )));
        }
        Ok(versions.remove(0))
    }

/// Resolves the newest compatible version and downloads its primary file.
/// # Arguments
/// * `project_id` - Resource project identifier.
/// * `loader` - Mod loader filter, when applicable.
/// * `game_version` - Minecraft version filter, when applicable.
/// * `dest_dir` - Destination directory for the downloaded file.
/// # Returns
/// The path of the verified downloaded file.
/// # Examples
/// ```rust,ignore
/// let _ = value.install_latest(/* value */, /* value */, /* value */, /* value */);
/// ```
    pub fn install_latest(
        &self,
        project_id: &str,
        loader: Option<&str>,
        game_version: Option<&str>,
        dest_dir: &Path,
    ) -> Result<PathBuf> {
        let version = self.latest_compatible_version(project_id, loader, game_version)?;
        let file = version.best_file().ok_or_else(|| {
            Error::NotFound(format!("downloadable file for project {project_id}"))
        })?;
        crate::download_resource_file(self.client(), file, dest_dir)
    }

/// Builds the Modrinth project versions endpoint URL.
/// # Arguments
/// * `project_id` - Resource project identifier.
/// * `loader` - Mod loader filter, when applicable.
/// * `game_version` - Minecraft version filter, when applicable.
/// # Returns
/// A fully encoded versions endpoint URL.
/// # Examples
/// ```rust,ignore
/// let _ = value.versions_url(/* value */, /* value */, /* value */);
/// ```
    fn versions_url(
        &self,
        project_id: &str,
        loader: Option<&str>,
        game_version: Option<&str>,
    ) -> Result<String> {
        let mut url = format!(
            "{}/project/{}/version",
            self.base_url(),
            encode_component(project_id)
        );
        let mut params = Vec::new();
        if let Some(loader) = loader.map(str::trim).filter(|value| !value.is_empty()) {
            let encoded = encode_component(&serde_json::to_string(&[loader])?);
            params.push(format!("loaders={encoded}"));
        }
        if let Some(version) = game_version
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let encoded = encode_component(&serde_json::to_string(&[version])?);
            params.push(format!("game_versions={encoded}"));
        }
        if !params.is_empty() {
            url.push('?');
            url.push_str(&params.join("&"));
        }
        Ok(url)
    }
}
