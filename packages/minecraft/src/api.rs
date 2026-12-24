//! Synchronous HTTP client for Mojang's vanilla launcher metadata APIs.

use std::time::Duration;

use serde::de::DeserializeOwned;

use crate::endpoints;
use crate::error::{Error, Result};
use crate::model::{AssetIndex, VersionDetails, VersionManifest};
use crate::platform::Platform;
use crate::resolve::{ResolvedVersion, resolve_inheritance, resolve_version};

/// Synchronous client for Mojang's launcher metadata APIs.
///
/// Uses a `ureq` agent with a 30 second global timeout. All network calls are blocking; call from
/// a worker thread if the UI must stay responsive.
pub struct MinecraftApi {
    agent: ureq::Agent,
    manifest_url: String,
}

impl Default for MinecraftApi {
    fn default() -> Self {
        Self::new()
    }
}

impl MinecraftApi {
    /// Creates a client pointing at Mojang's official `version_manifest_v2.json`.
    pub fn new() -> Self {
        Self::with_manifest_url(endpoints::VERSION_MANIFEST_URL)
    }

    /// Creates a client with a custom manifest URL (mirror or test server).
    pub fn with_manifest_url(manifest_url: impl Into<String>) -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .build();
        MinecraftApi {
            agent: config.into(),
            manifest_url: manifest_url.into(),
        }
    }

    /// Fetches and parses the version manifest (latest ids + every version URL).
    pub fn fetch_manifest(&self) -> Result<VersionManifest> {
        self.fetch_json(&self.manifest_url)
    }

    /// GETs `url`, reads the response body as text and deserializes it as JSON into `T`.
    pub fn fetch_json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let mut response = self
            .agent
            .get(url)
            .call()
            .map_err(|err| Error::Http(err.to_string()))?;
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|err| Error::Http(err.to_string()))?;
        Ok(serde_json::from_str(&body)?)
    }

    /// Fetches a version detail JSON from an explicit URL (usually a manifest entry's `url`).
    pub fn fetch_version_url(&self, url: &str) -> Result<VersionDetails> {
        self.fetch_json(url)
    }

    /// Looks up `id` in the manifest and fetches its version detail JSON.
    ///
    /// Returns [`Error::VersionNotFound`] when the id is not listed in the manifest.
    pub fn fetch_version(&self, id: &str) -> Result<VersionDetails> {
        let manifest = self.fetch_manifest()?;
        let entry = manifest
            .versions
            .iter()
            .find(|v| v.id == id)
            .ok_or_else(|| Error::VersionNotFound(id.to_string()))?;
        self.fetch_version_url(&entry.url)
    }

    /// Fetches and parses an asset index JSON from its `assetIndex.url`.
    pub fn fetch_asset_index(&self, url: &str) -> Result<AssetIndex> {
        self.fetch_json(url)
    }

    /// Fetches a version and resolves its full `inheritsFrom` chain into one merged document.
    pub fn fetch_version_chain(&self, id: &str) -> Result<VersionDetails> {
        let manifest = self.fetch_manifest()?;
        let root_entry = manifest
            .versions
            .iter()
            .find(|v| v.id == id)
            .ok_or_else(|| Error::VersionNotFound(id.to_string()))?;
        let root = self.fetch_version_url(&root_entry.url)?;
        resolve_inheritance(root, |parent_id| {
            let entry = manifest
                .versions
                .iter()
                .find(|v| v.id == parent_id)
                .ok_or_else(|| Error::VersionNotFound(parent_id.to_string()))?;
            self.fetch_version_url(&entry.url)
        })
    }

    /// Fetches a version chain and resolves libraries, natives and launch metadata for `platform`.
    pub fn resolve(&self, id: &str, platform: &Platform) -> Result<ResolvedVersion> {
        let details = self.fetch_version_chain(id)?;
        resolve_version(&details, platform)
    }
}
