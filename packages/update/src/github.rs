//! GitHub Releases API client for update checks and release assets.

use less_error::Result;
use less_http_client::HttpClient;

use crate::asset::{CHECKSUMS_ASSET, RELEASE_NOTES_ASSET, select_named_asset};
use crate::checksum::checksum_for;
use crate::model::{Release, ReleaseAsset};
use crate::release_notes::ReleaseNotes;

mod raw;

use raw::{RawRelease, parse_release};

/// Default GitHub repository that publishes Less Launcher releases.
pub const DEFAULT_REPO: &str = "PlayerNguyen/less-launcher-rust";
const DEFAULT_API_BASE: &str = "https://api.github.com";
const USER_AGENT: &str = "less-launcher-updater";

/// Client for the GitHub Releases API of one repository.
#[derive(Clone)]
pub struct GitHubReleases {
    client: HttpClient,
    repo: String,
    api_base: String,
    token: Option<String>,
}

impl GitHubReleases {
    /// Creates a client for `repo` (`owner/name`) using the public GitHub API.
    ///
    /// # Arguments
    ///
    /// * `repo` - Repository identifier in `owner/name` form.
    ///
    /// # Returns
    ///
    /// A [`GitHubReleases`] client targeting the default GitHub API base URL.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let client = GitHubReleases::new("PlayerNguyen/less-launcher-rust");
    /// ```
    pub fn new(repo: impl Into<String>) -> Self {
        Self::with_base_url(repo, DEFAULT_API_BASE)
    }

    /// Creates a client with a custom API base URL (tests and mirrors).
    ///
    /// # Arguments
    ///
    /// * `repo` - Repository identifier in `owner/name` form.
    /// * `api_base` - Base URL of the GitHub-compatible API, with or without a trailing slash.
    ///
    /// # Returns
    ///
    /// A [`GitHubReleases`] client using a fresh HTTP client and the supplied base URL.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let client = GitHubReleases::with_base_url("owner/repo", "http://localhost:8080");
    /// ```
    pub fn with_base_url(repo: impl Into<String>, api_base: impl Into<String>) -> Self {
        Self::with_client(HttpClient::new(), repo, api_base)
    }

    /// Creates a client using an existing HTTP client and API base URL.
    ///
    /// # Arguments
    ///
    /// * `client` - Shared HTTP client used for API and asset requests.
    /// * `repo` - Repository identifier in `owner/name` form.
    /// * `api_base` - Base URL of the GitHub-compatible API; trailing slashes are trimmed.
    ///
    /// # Returns
    ///
    /// A [`GitHubReleases`] client configured with the supplied HTTP client and base URL.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let client = GitHubReleases::with_client(HttpClient::new(), "owner/repo", "https://api.github.com");
    /// ```
    pub fn with_client(
        client: HttpClient,
        repo: impl Into<String>,
        api_base: impl Into<String>,
    ) -> Self {
        GitHubReleases {
            client,
            repo: repo.into(),
            api_base: api_base.into().trim_end_matches('/').to_string(),
            token: None,
        }
    }

    /// Adds an optional GitHub token to raise the API rate limit.
    ///
    /// # Arguments
    ///
    /// * `token` - GitHub API token sent as a bearer token on release API requests.
    ///
    /// # Returns
    ///
    /// The updated client with authentication enabled.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let client = GitHubReleases::new("owner/repo").with_token("ghp_example");
    /// ```
    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Fetches releases (newest first as returned by GitHub), skipping non-semver tags.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// All releases whose tag parses as a semantic version, or an HTTP/JSON error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let releases = GitHubReleases::new("owner/repo").fetch_releases()?;
    /// ```
    pub fn fetch_releases(&self) -> Result<Vec<Release>> {
        let url = format!(
            "{}/repos/{}/releases?per_page=100",
            self.api_base, self.repo
        );
        let auth = self.token.as_deref().map(|token| format!("Bearer {token}"));
        let mut headers = vec![
            ("Accept", "application/vnd.github+json"),
            ("X-GitHub-Api-Version", "2022-11-28"),
            ("User-Agent", USER_AGENT),
        ];
        if let Some(auth) = auth.as_deref() {
            headers.push(("Authorization", auth));
        }
        let body = self.client.get_text_with_headers(&url, &headers)?;
        let raw: Vec<RawRelease> = serde_json::from_str(&body)?;
        Ok(raw.into_iter().filter_map(parse_release).collect())
    }

    /// Returns the highest stable (published, non-prerelease) release, if any.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// `Some(release)` for the greatest non-draft, non-prerelease version, or `None` when no
    /// stable release exists.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if let Some(release) = GitHubReleases::new("owner/repo").latest_stable()? {
    ///     println!("{}", release.tag);
    /// }
    /// ```
    pub fn latest_stable(&self) -> Result<Option<Release>> {
        let releases = self.fetch_releases()?;
        Ok(releases
            .into_iter()
            .filter(Release::is_stable)
            .max_by(|left, right| left.version.cmp(&right.version)))
    }

    /// Fetches a small release asset as text.
    ///
    /// # Arguments
    ///
    /// * `asset` - Release asset whose download URL should be fetched as UTF-8 text.
    ///
    /// # Returns
    ///
    /// The response body as a string, or an HTTP error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let manifest = client.fetch_asset_text(checksum_asset)?;
    /// ```
    pub fn fetch_asset_text(&self, asset: &ReleaseAsset) -> Result<String> {
        self.client
            .get_text_with_headers(&asset.download_url, &[("User-Agent", USER_AGENT)])
    }

    /// Fetches and parses the `release-notes.json` asset of `release`.
    ///
    /// # Arguments
    ///
    /// * `release` - Release whose `release-notes.json` asset should be downloaded.
    ///
    /// # Returns
    ///
    /// Parsed and validated [`ReleaseNotes`], or an error when the asset is missing or invalid.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let notes = client.fetch_release_notes(&release)?;
    /// println!("{}", notes.item_count());
    /// ```
    pub fn fetch_release_notes(&self, release: &Release) -> Result<ReleaseNotes> {
        let asset = select_named_asset(release, RELEASE_NOTES_ASSET)?;
        let text = self.fetch_asset_text(asset)?;
        ReleaseNotes::parse(&text)
    }

    /// Resolves the expected SHA-256 digest of `asset_name` from the release's checksum manifest.
    ///
    /// # Arguments
    ///
    /// * `release` - Release carrying the `SHA256SUMS.txt` asset.
    /// * `asset_name` - File name whose checksum line should be looked up.
    ///
    /// # Returns
    ///
    /// The matching SHA-256 digest as a string, or an error when the asset or entry is missing.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let digest = client.fetch_checksum(&release, "less-launcher-windows-x64.zip")?;
    /// ```
    pub fn fetch_checksum(&self, release: &Release, asset_name: &str) -> Result<String> {
        let asset = select_named_asset(release, CHECKSUMS_ASSET)?;
        let text = self.fetch_asset_text(asset)?;
        checksum_for(&text, asset_name)
    }
}

#[cfg(test)]
#[path = "test_github.rs"]
mod tests;
