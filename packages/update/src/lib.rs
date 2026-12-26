#![warn(missing_docs)]

//! Launcher auto-update core for Less Launcher.
//!
//! This package handles the non-UI half of auto-updating: semantic version comparison, reading
//! GitHub Releases metadata, choosing the right Windows/macOS asset, streaming and verifying
//! downloads, and parsing/aggregating the `release-notes.json` asset shown after updating.
//! Network calls use [`less_http_client::HttpClient`] and are blocking; run them from a worker
//! thread, never from the UI thread.

mod apply;
mod asset;
mod checksum;
mod download;
mod github;
mod model;
mod release_notes;
mod version;

pub use apply::{cleanup_stale_backup, install_update, launch_installed};

pub use asset::{
    CHECKSUMS_ASSET, MACOS_UNIVERSAL_SUFFIX, RELEASE_NOTES_ASSET, UpdateTarget, WINDOWS_X64_SUFFIX,
    is_safe_asset_name, select_asset, select_named_asset,
};
pub use checksum::{checksum_for, is_sha256_hex, parse_checksums};
pub use download::{download_asset, verify_file_sha256};
pub use github::{DEFAULT_REPO, GitHubReleases};
pub use model::{Release, ReleaseAsset};
pub use release_notes::{ReleaseArea, ReleaseNotes, aggregate_notes, merge_release_notes};
pub use version::{Version, is_update_available};

#[cfg(any(test, feature = "test-support"))]
#[path = "test_lib.rs"]
pub mod test_support;
