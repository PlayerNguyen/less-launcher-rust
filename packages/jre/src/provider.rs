//! Java runtime download providers.
//!
//! [`JreProvider`] abstracts a source of downloadable JRE archives. [`Adoptium`] is the
//! first supported provider (Eclipse Temurin); more providers can implement the same trait.

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use less_error::{Error, Result};

/// Major Java versions offered for download in the UI.
pub const DEFAULT_JRE_MAJORS: &[u32] = &[8, 11, 17, 21];

/// Operating system targeted by a JRE download.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JreOs {
    /// Microsoft Windows.
    Windows,
    /// Linux.
    Linux,
    /// Apple macOS.
    MacOs,
}

impl JreOs {
    /// Current build target operating system.
    pub const fn current() -> Self {
        if cfg!(target_os = "windows") {
            JreOs::Windows
        } else if cfg!(target_os = "macos") {
            JreOs::MacOs
        } else {
            JreOs::Linux
        }
    }

    /// Operating system identifier used by Adoptium's API.
    pub const fn adoptium_name(self) -> &'static str {
        match self {
            JreOs::Windows => "windows",
            JreOs::Linux => "linux",
            JreOs::MacOs => "mac",
        }
    }
}

/// CPU architecture targeted by a JRE download.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JreArch {
    /// 64-bit x86 (`x86_64`/`amd64`).
    X64,
    /// 64-bit ARM (`aarch64`/`arm64`).
    Aarch64,
    /// 32-bit x86.
    X86,
    /// 32-bit ARM.
    Arm,
}

impl JreArch {
    /// Current build target CPU architecture.
    pub const fn current() -> Self {
        if cfg!(target_arch = "x86_64") {
            JreArch::X64
        } else if cfg!(target_arch = "aarch64") {
            JreArch::Aarch64
        } else if cfg!(target_arch = "x86") {
            JreArch::X86
        } else {
            JreArch::Arm
        }
    }

    /// Architecture identifier used by Adoptium's API.
    pub const fn adoptium_name(self) -> &'static str {
        match self {
            JreArch::X64 => "x64",
            JreArch::Aarch64 => "aarch64",
            JreArch::X86 => "x86",
            JreArch::Arm => "arm",
        }
    }
}

/// OS + architecture pair for a JRE download.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JrePlatform {
    /// Target operating system.
    pub os: JreOs,
    /// Target CPU architecture.
    pub arch: JreArch,
}

impl JrePlatform {
    /// Creates a platform pair.
    pub const fn new(os: JreOs, arch: JreArch) -> Self {
        JrePlatform { os, arch }
    }

    /// Platform of the running machine.
    pub const fn current() -> Self {
        JrePlatform::new(JreOs::current(), JreArch::current())
    }
}

/// Resolved downloadable JRE release metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JreRelease {
    /// Provider id that produced this release.
    pub provider_id: String,
    /// Requested major Java version.
    pub major: u32,
    /// Vendor/release version string (for example `21.0.5+11`).
    pub version: String,
    /// Direct URL to the archive.
    pub download_url: String,
    /// Archive file name (used to pick the extractor).
    pub archive_name: String,
    /// Optional SHA-256 checksum advertised by the provider.
    pub checksum: Option<String>,
}

/// A source of downloadable JDK/JRE archives.
pub trait JreProvider {
    /// Stable provider identifier (also used as an install directory name).
    fn id(&self) -> &'static str;

    /// Human-readable provider name.
    fn label(&self) -> &'static str;

    /// Builds the archive URL for `major` without performing network I/O.
    fn download_url(&self, major: u32, platform: JrePlatform) -> String;

    /// Fetches release metadata for `major`.
    fn resolve(&self, major: u32, platform: JrePlatform) -> Result<JreRelease>;

    /// Downloads `release`'s archive to `dest`.
    fn download(&self, release: &JreRelease, dest: &Path) -> Result<()> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(600)))
            .build()
            .into();
        let mut response = agent
            .get(&release.download_url)
            .call()
            .map_err(|err| Error::Http(err.to_string()))?;
        let mut reader = response.body_mut().as_reader();
        let mut file = fs::File::create(dest)?;
        io::copy(&mut reader, &mut file).map_err(|err| Error::Http(err.to_string()))?;
        Ok(())
    }

    /// Downloads `release`'s archive while polling `cancel` so long downloads can be aborted.
    fn download_with_cancel(
        &self,
        release: &JreRelease,
        dest: &Path,
        cancel: &AtomicBool,
    ) -> Result<()> {
        if cancel.load(Ordering::SeqCst) {
            return Err(Error::Other("download cancelled".into()));
        }
        self.download(release, dest)
    }
}

/// Eclipse Adoptium (Temurin) JRE provider.
#[derive(Clone, Debug)]
pub struct Adoptium {
    base_url: String,
    agent: ureq::Agent,
}

impl Default for Adoptium {
    fn default() -> Self {
        Self::new()
    }
}

impl Adoptium {
    /// Base URL of Adoptium's public API.
    pub const API_BASE_URL: &'static str = "https://api.adoptium.net/v3";

    /// Creates an Adoptium provider using the public API.
    pub fn new() -> Self {
        Self::with_base_url(Self::API_BASE_URL)
    }

    /// Creates an Adoptium provider with a custom API base URL (mirrors and tests).
    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .build()
            .into();
        Adoptium { base_url, agent }
    }

    /// Direct binary download URL (redirects to the provider's archive link).
    pub fn download_url(&self, major: u32, platform: JrePlatform) -> String {
        format!(
            "{}/binary/latest/{major}/ga/{}/{}/jre/hotspot/normal/eclipse",
            self.base_url,
            platform.os.adoptium_name(),
            platform.arch.adoptium_name()
        )
    }

    /// Metadata endpoint listing the latest JRE asset for `major`.
    pub fn assets_url(&self, major: u32, platform: JrePlatform) -> String {
        format!(
            "{}/assets/latest/{major}/hotspot?architecture={}&image_type=jre&os={}&vendor=eclipse",
            self.base_url,
            platform.arch.adoptium_name(),
            platform.os.adoptium_name()
        )
    }

    fn parse_release(
        &self,
        major: u32,
        platform: JrePlatform,
        body: &str,
    ) -> Result<JreRelease> {
        let value: serde_json::Value = serde_json::from_str(body)?;
        let entries = value
            .as_array()
            .ok_or_else(|| Error::InvalidInput("Adoptium assets response is not an array".into()))?;
        let first = entries
            .first()
            .ok_or_else(|| Error::NotFound(format!("Adoptium JRE {major} for {platform:?}")))?;
        let package = &first["binary"]["package"];
        let url = package["link"]
            .as_str()
            .ok_or_else(|| Error::InvalidInput("Adoptium asset is missing binary.package.link".into()))?;
        let archive_name = package["name"]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| {
                url.rsplit('/')
                    .next()
                    .filter(|name| !name.is_empty())
                    .unwrap_or("jre-archive")
                    .to_string()
            });
        let version = first["version"]["openjdk_version"]
            .as_str()
            .or_else(|| first["release_name"].as_str())
            .map(str::to_string)
            .unwrap_or_else(|| major.to_string());
        let checksum = package["checksum"]
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .map(str::to_string);
        Ok(JreRelease {
            provider_id: self.id().to_string(),
            major,
            version,
            download_url: url.to_string(),
            archive_name,
            checksum,
        })
    }
}

impl JreProvider for Adoptium {
    fn id(&self) -> &'static str {
        "adoptium"
    }

    fn label(&self) -> &'static str {
        "Eclipse Adoptium (Temurin)"
    }

    fn download_url(&self, major: u32, platform: JrePlatform) -> String {
        Adoptium::download_url(self, major, platform)
    }

    fn resolve(&self, major: u32, platform: JrePlatform) -> Result<JreRelease> {
        let mut response = self
            .agent
            .get(&self.assets_url(major, platform))
            .call()
            .map_err(|err| Error::Http(err.to_string()))?;
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|err| Error::Http(err.to_string()))?;
        self.parse_release(major, platform, &body)
    }

    fn download_with_cancel(
        &self,
        release: &JreRelease,
        dest: &Path,
        cancel: &AtomicBool,
    ) -> Result<()> {
        if cancel.load(Ordering::SeqCst) {
            return Err(Error::Other("download cancelled".into()));
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(600)))
            .build()
            .into();
        let mut response = agent
            .get(&release.download_url)
            .call()
            .map_err(|err| Error::Http(err.to_string()))?;
        let mut reader = response.body_mut().as_reader();
        let mut file = fs::File::create(dest)?;
        let mut buffer = [0u8; 64 * 1024];
        loop {
            if cancel.load(Ordering::SeqCst) {
                let _ = file.flush();
                return Err(Error::Other("download cancelled".into()));
            }
            let read = reader
                .read(&mut buffer)
                .map_err(|err| Error::Http(err.to_string()))?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read])?;
        }
        file.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn windows_x64() -> JrePlatform {
        JrePlatform::new(JreOs::Windows, JreArch::X64)
    }

    #[test]
    fn adoptium_builds_binary_and_assets_urls() {
        let provider = Adoptium::new();
        let url = provider.download_url(21, windows_x64());
        assert_eq!(
            url,
            "https://api.adoptium.net/v3/binary/latest/21/ga/windows/x64/jre/hotspot/normal/eclipse"
        );
        assert_eq!(
            provider.assets_url(17, JrePlatform::new(JreOs::MacOs, JreArch::Aarch64)),
            "https://api.adoptium.net/v3/assets/latest/17/hotspot?architecture=aarch64&image_type=jre&os=mac&vendor=eclipse"
        );
    }

    #[test]
    fn adoptium_parses_asset_metadata() {
        let provider = Adoptium::new();
        let body = r#"[
            {
                "binary": {
                    "package": {
                        "checksum": "abc123",
                        "link": "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.5%2B11/OpenJDK21U-jre_x64_windows_hotspot_21.0.5_11.zip",
                        "name": "OpenJDK21U-jre_x64_windows_hotspot_21.0.5_11.zip"
                    }
                },
                "release_name": "jdk-21.0.5+11",
                "version": { "openjdk_version": "21.0.5+11-LTS" }
            }
        ]"#;
        let release = provider.parse_release(21, windows_x64(), body).unwrap();
        assert_eq!(release.provider_id, "adoptium");
        assert_eq!(release.major, 21);
        assert_eq!(release.version, "21.0.5+11-LTS");
        assert_eq!(release.checksum.as_deref(), Some("abc123"));
        assert!(release.archive_name.ends_with(".zip"));
        assert!(release.download_url.starts_with("https://github.com/"));
    }

    #[test]
    fn adoptium_rejects_empty_asset_list() {
        let provider = Adoptium::new();
        assert!(matches!(
            provider.parse_release(21, windows_x64(), "[]"),
            Err(Error::NotFound(_))
        ));
    }
}
