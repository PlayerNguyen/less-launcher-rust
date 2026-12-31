//! Platform asset naming and selection for GitHub Releases.

use less_error::{Error, Result};

use crate::model::{Release, ReleaseAsset};

/// Checksum manifest asset published with every release.
pub const CHECKSUMS_ASSET: &str = "SHA256SUMS.txt";
/// Structured release notes asset consumed by the launcher.
pub const RELEASE_NOTES_ASSET: &str = "release-notes.json";
/// Archive suffix for Windows x64 builds.
pub const WINDOWS_X64_SUFFIX: &str = "windows-x64.zip";
/// Archive suffix for the macOS universal app bundle.
pub const MACOS_UNIVERSAL_SUFFIX: &str = "macos-universal.zip";

/// Supported auto-update targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateTarget {
    /// Windows x86_64 portable zip.
    WindowsX64,
    /// macOS universal `.app` bundle zip (arm64 + x86_64).
    MacOsUniversal,
}

impl UpdateTarget {
    /// Resolves the running build's target, or an unsupported error on other platforms.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The current platform [`UpdateTarget`], or `Error::Unsupported` on other platforms.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let target = UpdateTarget::current()?;
    /// ```
    pub fn current() -> Result<Self> {
        if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            Ok(Self::WindowsX64)
        } else if cfg!(all(
            target_os = "macos",
            any(target_arch = "aarch64", target_arch = "x86_64")
        )) {
            Ok(Self::MacOsUniversal)
        } else {
            Err(Error::Unsupported(
                "auto-update is only supported on Windows x64 and macOS".into(),
            ))
        }
    }

    /// Archive file suffix for this target.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The static archive suffix such as `windows-x64.zip` or `macos-universal.zip`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// assert_eq!(UpdateTarget::WindowsX64.archive_suffix(), "windows-x64.zip");
    /// ```
    pub const fn archive_suffix(self) -> &'static str {
        match self {
            Self::WindowsX64 => WINDOWS_X64_SUFFIX,
            Self::MacOsUniversal => MACOS_UNIVERSAL_SUFFIX,
        }
    }

    /// Expected release asset name for `tag` (which includes its leading `v`).
    ///
    /// # Arguments
    ///
    /// * `tag` - Release tag including its leading `v`, for example `v0.2.0`.
    ///
    /// # Returns
    ///
    /// The expected release archive file name for this target.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let name = UpdateTarget::WindowsX64.asset_name("v0.2.0");
    /// ```
    pub fn asset_name(self, tag: &str) -> String {
        format!("less-launcher-{tag}-{}", self.archive_suffix())
    }
}

/// Selects the update archive for `target` from `release`.
///
/// # Arguments
///
/// * `release` - Release whose assets are searched.
/// * `target` - Target platform whose archive name is expected.
///
/// # Returns
///
/// A reference to the matching [`ReleaseAsset`], or `Error::NotFound`.
///
/// # Examples
///
/// ```rust,ignore
/// let asset = select_asset(&release, UpdateTarget::MacOsUniversal)?;
/// ```
pub fn select_asset(release: &Release, target: UpdateTarget) -> Result<&ReleaseAsset> {
    let expected = target.asset_name(&release.tag);
    select_named_asset(release, &expected)
}

/// Selects an asset with an exact `name` from `release`.
///
/// # Arguments
///
/// * `release` - Release whose assets are searched.
/// * `name` - Exact asset file name to find.
///
/// # Returns
///
/// A reference to the matching [`ReleaseAsset`], or `Error::NotFound`.
///
/// # Examples
///
/// ```rust,ignore
/// let asset = select_named_asset(&release, "SHA256SUMS.txt")?;
/// ```
pub fn select_named_asset<'a>(release: &'a Release, name: &str) -> Result<&'a ReleaseAsset> {
    release
        .asset(name)
        .ok_or_else(|| Error::NotFound(format!("release {} has no {} asset", release.tag, name)))
}

/// Returns `true` when `name` is a plain file name safe to join under a cache directory.
///
/// # Arguments
///
/// * `name` - Candidate release asset file name.
///
/// # Returns
///
/// `true` when `name` is non-empty, not `.`/`..`, and contains only ASCII alphanumerics,
/// `.`, `-` or `_`.
///
/// # Examples
///
/// ```rust,ignore
/// assert!(is_safe_asset_name("less-launcher-v0.2.0-windows-x64.zip"));
/// assert!(!is_safe_asset_name("../evil.zip"));
/// ```
pub fn is_safe_asset_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

#[cfg(test)]
#[path = "test_asset.rs"]
mod tests;
