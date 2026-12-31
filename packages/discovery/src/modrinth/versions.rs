//! Modrinth project version lookup for installing compatible files.

use std::path::{Path, PathBuf};

use less_error::{Error, Result};

use crate::ProjectVersion;

use super::encode::encode_component;
use super::raw::RawVersion;
use super::{ModrinthClient, USER_AGENT};

impl ModrinthClient {
    /// Fetches versions for `project_id`, optionally filtered by loader and Minecraft version.
    ///
    /// Results are returned newest-first by publish date.
    pub fn fetch_versions(
        &self,
        project_id: &str,
        loader: Option<&str>,
        game_version: Option<&str>,
    ) -> Result<Vec<ProjectVersion>> {
        let url = self.versions_url(project_id, loader, game_version)?;
        let body = self.client().get_text_with_headers(
            &url,
            &[("User-Agent", USER_AGENT), ("Accept", "application/json")],
        )?;
        let raw: Vec<RawVersion> = serde_json::from_str(&body)?;
        let mut versions: Vec<ProjectVersion> = raw.into_iter().map(Into::into).collect();
        versions.sort_by(|left, right| right.date_published.cmp(&left.date_published));
        Ok(versions)
    }

    /// Fetches the newest version matching the loader and game version filters.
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

    /// Resolves the newest compatible version and downloads its primary file into `dest_dir`.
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
