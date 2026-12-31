//! Synchronous HTTP client implementation for Mojang's vanilla launcher metadata APIs.

use std::time::Duration;

use serde::de::DeserializeOwned;

use crate::endpoints;
use less_error::{Error, Result};
use crate::resolve::{resolve_inheritance, resolve_version};
use crate::types::{
    AssetIndex, MinecraftApi, Platform, ResolvedVersion, VersionDetails, VersionManifest,
};

impl Default for MinecraftApi {
    /// Creates a default client pointing at Mojang's official manifest.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`MinecraftApi`] client configured with the official manifest URL.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let api = MinecraftApi::default();
    /// ```
    fn default() -> Self {
        Self::new()
    }
}

impl MinecraftApi {
    /// Creates a client pointing at Mojang's official `version_manifest_v2.json`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`MinecraftApi`] client configured with Mojang's official manifest URL.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let api = MinecraftApi::new();
    /// ```
    pub fn new() -> Self {
        Self::with_manifest_url(endpoints::VERSION_MANIFEST_URL)
    }

    /// Creates a client with a custom manifest URL (mirror or test server).
    ///
    /// # Arguments
    ///
    /// * `manifest_url` - Base URL or full URL of the version manifest, converted into an owned `String`.
    ///
    /// # Returns
    ///
    /// A [`MinecraftApi`] client configured with the given manifest URL and a 30-second request timeout.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let api = MinecraftApi::with_manifest_url("https://mirror.example/manifest.json");
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A `Result` containing the parsed [`VersionManifest`] on success, or an HTTP/JSON error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let manifest = api.fetch_manifest()?;
    /// ```
    pub fn fetch_manifest(&self) -> Result<VersionManifest> {
        self.fetch_json(&self.manifest_url)
    }

    /// GETs `url` and returns the response body as text.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute HTTP(S) URL to request.
    ///
    /// # Returns
    ///
    /// A `Result` containing the response body as a UTF-8 `String`, or [`Error::Http`] on failure.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let body = api.fetch_text("https://piston-meta.mojang.com/...")?;
    /// ```
    pub fn fetch_text(&self, url: &str) -> Result<String> {
        let mut response = self
            .agent
            .get(url)
            .call()
            .map_err(|err| Error::Http(err.to_string()))?;
        response
            .body_mut()
            .read_to_string()
            .map_err(|err| Error::Http(err.to_string()))
    }

    /// GETs `url`, reads the response body as text and deserializes it as JSON into `T`.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute HTTP(S) URL to request.
    ///
    /// # Returns
    ///
    /// A `Result` containing the deserialized `T` value, or an HTTP/JSON error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let manifest: VersionManifest = api.fetch_json("https://.../version_manifest_v2.json")?;
    /// ```
    pub fn fetch_json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let body = self.fetch_text(url)?;
        Ok(serde_json::from_str(&body)?)
    }

    /// Fetches a version detail JSON from an explicit URL (usually a manifest entry's `url`).
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL of a version detail JSON document.
    ///
    /// # Returns
    ///
    /// A `Result` containing the parsed [`VersionDetails`], or an HTTP/JSON error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let details = api.fetch_version_url("https://piston-meta.mojang.com/.../1.21.json")?;
    /// ```
    pub fn fetch_version_url(&self, url: &str) -> Result<VersionDetails> {
        self.fetch_json(url)
    }

    /// Looks up `id` in the manifest and fetches its version detail JSON.
    ///
    /// Returns [`Error::NotFound`] when the id is not listed in the manifest.
    ///
    /// # Arguments
    ///
    /// * `id` - Minecraft version identifier to look up, such as `"1.21.1"`.
    ///
    /// # Returns
    ///
    /// A `Result` containing the parsed [`VersionDetails`], or [`Error::NotFound`] or a fetch/parse error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let details = api.fetch_version("1.21.1")?;
    /// ```
    pub fn fetch_version(&self, id: &str) -> Result<VersionDetails> {
        let manifest = self.fetch_manifest()?;
        let entry = manifest
            .versions
            .iter()
            .find(|v| v.id == id)
            .ok_or_else(|| Error::NotFound(format!("minecraft version {id}")))?;
        self.fetch_version_url(&entry.url)
    }

    /// Fetches and parses an asset index JSON from its `assetIndex.url`.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL of the asset index JSON document.
    ///
    /// # Returns
    ///
    /// A `Result` containing the parsed [`AssetIndex`], or an HTTP/JSON error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let index = api.fetch_asset_index("https://piston-meta.mojang.com/.../assets.json")?;
    /// ```
    pub fn fetch_asset_index(&self, url: &str) -> Result<AssetIndex> {
        self.fetch_json(url)
    }

    /// Fetches a version and resolves its full `inheritsFrom` chain into one merged document.
    ///
    /// # Arguments
    ///
    /// * `id` - Minecraft version identifier whose inheritance chain should be resolved.
    ///
    /// # Returns
    ///
    /// A `Result` containing the merged [`VersionDetails`], or a lookup/fetch/inheritance error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let chain = api.fetch_version_chain("1.21.1-Fabric")?;
    /// ```
    pub fn fetch_version_chain(&self, id: &str) -> Result<VersionDetails> {
        let manifest = self.fetch_manifest()?;
        let root_entry = manifest
            .versions
            .iter()
            .find(|v| v.id == id)
            .ok_or_else(|| Error::NotFound(format!("minecraft version {id}")))?;
        let root = self.fetch_version_url(&root_entry.url)?;
        resolve_inheritance(root, |parent_id| {
            let entry = manifest
                .versions
                .iter()
                .find(|v| v.id == parent_id)
                .ok_or_else(|| Error::NotFound(format!("minecraft version {parent_id}")))?;
            self.fetch_version_url(&entry.url)
        })
    }

    /// Fetches a version chain and resolves libraries, natives and launch metadata for `platform`.
    ///
    /// # Arguments
    ///
    /// * `id` - Minecraft version identifier to resolve.
    /// * `platform` - Target operating system and architecture used to filter rules and natives.
    ///
    /// # Returns
    ///
    /// A `Result` containing the [`ResolvedVersion`], or a lookup/fetch/resolution error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let resolved = api.resolve("1.21.1", &Platform::current())?;
    /// ```
    pub fn resolve(&self, id: &str, platform: &Platform) -> Result<ResolvedVersion> {
        let details = self.fetch_version_chain(id)?;
        resolve_version(&details, platform)
    }
}
