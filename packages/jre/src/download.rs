//! Download and extraction of JRE archives through a [`JreProvider`].

use std::fs;
use std::io::{self, Read};
#[cfg(test)]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use less_error::{Error, Result};

use crate::provider::{JrePlatform, JreProvider};
use crate::{JavaInstallation, inspect_java_home, java_executable_name, sorted_child_dirs};

/// Downloads and installs a JRE for `major` under `install_root`.
///
/// The resulting layout is `<install_root>/<provider id>/java-<major>/`, containing `bin/java`
/// (`bin/java.exe` on Windows). Returns the detected installation with the executable path.
///
/// # Arguments
///
/// * `provider` - JRE provider used to resolve and download the release.
/// * `major` - Requested major Java version (for example `17` or `21`).
/// * `install_root` - Root directory under which the provider-specific install directory is created.
/// * `platform` - Target operating system and CPU architecture.
///
/// # Returns
///
/// The detected [`JavaInstallation`] for the installed runtime, or an error when resolution,
/// download, extraction or inspection fails.
///
/// # Examples
///
/// ```rust,ignore
/// let installation = download_jre(&adoptium, 21, &install_root, JrePlatform::current())?;
/// ```
pub fn download_jre(
    provider: &dyn JreProvider,
    major: u32,
    install_root: &Path,
    platform: JrePlatform,
) -> Result<JavaInstallation> {
    let cancel = AtomicBool::new(false);
    download_jre_cancellable(provider, major, install_root, platform, &cancel)
}

/// Builds the cancellation error returned when a download is aborted.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// An [`Error::Other`] carrying the `download cancelled` message.
///
/// # Examples
///
/// ```rust,ignore
/// let err = cancelled();
/// assert!(err.to_string().contains("download cancelled"));
/// ```
fn cancelled() -> Error {
    Error::Other("download cancelled".into())
}

/// Downloads and installs a JRE for `major`, aborting and cleaning up when `cancel` is set.
///
/// The resulting layout is `<install_root>/<provider id>/java-<major>/`. If cancellation happens
/// after the new runtime was moved into place, that directory is removed as well.
///
/// # Arguments
///
/// * `provider` - JRE provider used to resolve and download the release.
/// * `major` - Requested major Java version (for example `17` or `21`).
/// * `install_root` - Root directory under which the provider-specific install directory is created.
/// * `platform` - Target operating system and CPU architecture.
/// * `cancel` - Atomic flag polled during the operation; when set, the download aborts.
///
/// # Returns
///
/// The detected [`JavaInstallation`] for the installed runtime, or an error when cancelled or when
/// resolution, download, extraction or inspection fails.
///
/// # Examples
///
/// ```rust,ignore
/// let cancel = AtomicBool::new(false);
/// let installation = download_jre_cancellable(
///     &adoptium,
///     21,
///     &install_root,
///     JrePlatform::current(),
///     &cancel,
/// )?;
/// ```
pub fn download_jre_cancellable(
    provider: &dyn JreProvider,
    major: u32,
    install_root: &Path,
    platform: JrePlatform,
    cancel: &AtomicBool,
) -> Result<JavaInstallation> {
    // Preserve the historical layout by placing scratch space under the install root unless a
    // caller explicitly supplies the launcher's `cache/tmp` directory.
    download_jre_cancellable_with_scratch(
        provider,
        major,
        install_root,
        &install_root.join("cache").join("tmp"),
        platform,
        cancel,
    )
}

/// Same as [`download_jre_cancellable`] but keeps partial downloads, installer cache and
/// extraction staging under `scratch_root` (for example `<app data>/cache/tmp`).
///
/// # Arguments
///
/// * `provider` - JRE provider used to resolve and download the release.
/// * `major` - Requested major Java version (for example `17` or `21`).
/// * `install_root` - Root directory under which the provider-specific install directory is created.
/// * `scratch_root` - Directory used for temporary download and extraction files.
/// * `platform` - Target operating system and CPU architecture.
/// * `cancel` - Atomic flag polled during the operation; when set, the download aborts.
///
/// # Returns
///
/// The detected [`JavaInstallation`] for the installed runtime, or an error when cancelled or when
/// resolution, download, extraction or inspection fails.
///
/// # Examples
///
/// ```rust,ignore
/// let cancel = AtomicBool::new(false);
/// let installation = download_jre_cancellable_with_scratch(
///     &adoptium,
///     21,
///     &install_root,
///     &scratch_root,
///     JrePlatform::current(),
///     &cancel,
/// )?;
/// ```
pub fn download_jre_cancellable_with_scratch(
    provider: &dyn JreProvider,
    major: u32,
    install_root: &Path,
    scratch_root: &Path,
    platform: JrePlatform,
    cancel: &AtomicBool,
) -> Result<JavaInstallation> {
    if cancel.load(Ordering::SeqCst) {
        return Err(cancelled());
    }
    let release = provider.resolve(major, platform)?;
    if cancel.load(Ordering::SeqCst) {
        return Err(cancelled());
    }
    fs::create_dir_all(scratch_root)?;
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let download_dir = scratch_root.join(format!(
        "jre-download-{major}-{}-{unique}",
        std::process::id()
    ));
    if download_dir.exists() {
        fs::remove_dir_all(&download_dir)?;
    }
    fs::create_dir_all(&download_dir)?;
    let archive_path = download_dir.join("archive.bin");
    let result = (|| -> Result<JavaInstallation> {
        provider.download_with_cancel(&release, &archive_path, cancel)?;
        if cancel.load(Ordering::SeqCst) {
            return Err(cancelled());
        }
        install_jre_archive(
            &archive_path,
            major,
            provider.id(),
            install_root,
            scratch_root,
            Some(cancel),
        )
    })();
    let _ = fs::remove_dir_all(&download_dir);
    result
}

/// Extracts an already-downloaded JRE/JDK archive into `install_root/<provider>/java-<major>`.
///
/// Extraction staging lives under `scratch_root` so callers can keep temporary files in the
/// launcher's `cache/tmp` directory. When `cancel` is set before completion the installed target
/// is removed as well.
///
/// # Arguments
///
/// * `archive_path` - Path to the downloaded `.zip` or `.tar.gz` archive.
/// * `major` - Major Java version used in the target directory name.
/// * `provider_id` - Provider identifier used as the install directory name.
/// * `install_root` - Root directory under which the provider-specific install directory is created.
/// * `scratch_root` - Directory used for extraction staging.
/// * `cancel` - Optional atomic flag polled during extraction; when set, installation aborts.
///
/// # Returns
///
/// The detected [`JavaInstallation`] for the installed runtime, or an error when cancelled or when
/// extraction or inspection fails.
///
/// # Examples
///
/// ```rust,ignore
/// let installation = install_jre_archive(
///     &archive_path,
///     21,
///     "adoptium",
///     &install_root,
///     &scratch_root,
///     None,
/// )?;
/// ```
pub fn install_jre_archive(
    archive_path: &Path,
    major: u32,
    provider_id: &str,
    install_root: &Path,
    scratch_root: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<JavaInstallation> {
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
        return Err(cancelled());
    }
    let provider_dir = install_root.join(provider_id);
    fs::create_dir_all(&provider_dir)?;
    fs::create_dir_all(scratch_root)?;
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let staging = scratch_root.join(format!(
        "jre-{provider_id}-{major}-{}-{unique}",
        std::process::id()
    ));
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::create_dir_all(&staging)?;
    let target = provider_dir.join(format!("java-{major}"));

    let result = (|| -> Result<JavaInstallation> {
        let unpacked = staging.join("unpacked");
        fs::create_dir_all(&unpacked)?;
        extract_archive(archive_path, &unpacked)?;
        if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
            return Err(cancelled());
        }
        let home = find_java_home(&unpacked, 4).ok_or_else(|| {
            Error::NotFound(format!(
                "java executable inside archive {}",
                archive_path.display()
            ))
        })?;
        if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
            return Err(cancelled());
        }
        if target.exists() {
            fs::remove_dir_all(&target)?;
        }
        if home == unpacked {
            fs::rename(&unpacked, &target)?;
        } else {
            fs::rename(&home, &target)?;
        }
        if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
            let _ = fs::remove_dir_all(&target);
            return Err(cancelled());
        }
        inspect_java_home(&target).ok_or_else(|| {
            Error::Other(format!(
                "downloaded JRE is missing bin/{}",
                java_executable_name()
            ))
        })
    })();

    let _ = fs::remove_dir_all(&staging);
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
        let _ = fs::remove_dir_all(&target);
    }
    result
}

/// Finds the first directory under `root` that looks like a Java home.
///
/// # Arguments
///
/// * `root` - Directory to inspect, searching child directories recursively.
/// * `depth` - Remaining recursion depth; zero only checks `root` itself.
///
/// # Returns
///
/// The path to the first directory containing a Java executable, or `None` when none is found.
///
/// # Examples
///
/// ```rust,ignore
/// let home = find_java_home(&unpacked, 4);
/// ```
pub fn find_java_home(root: &Path, depth: usize) -> Option<PathBuf> {
    if inspect_java_home(root).is_some() {
        return Some(root.to_path_buf());
    }
    if depth == 0 || !root.is_dir() {
        return None;
    }
    sorted_child_dirs(root)
        .into_iter()
        .find_map(|child| find_java_home(&child, depth - 1))
}

/// Returns whether an archive should be extracted as a zip file.
///
/// # Arguments
///
/// * `path` - Path to the archive to inspect.
///
/// # Returns
///
/// `true` when the file starts with the zip `PK` signature or has a `.zip` extension.
///
/// # Examples
///
/// ```rust,ignore
/// assert!(is_zip_archive(&archive_path));
/// ```
fn is_zip_archive(path: &Path) -> bool {
    let mut header = [0u8; 4];
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(_) => return false,
    };
    let read = file.read(&mut header).unwrap_or(0);
    if read >= 2 && header[0] == b'P' && header[1] == b'K' {
        return true;
    }
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
}

/// Extracts a JRE archive into `dest`, choosing zip or tar.gz extraction.
///
/// # Arguments
///
/// * `archive_path` - Path to the downloaded archive.
/// * `dest` - Destination directory for extracted files.
///
/// # Returns
///
/// `Ok(())` when extraction succeeds, or an error on unsupported/corrupt archives or I/O failures.
///
/// # Examples
///
/// ```rust,ignore
/// extract_archive(&archive_path, &unpacked)?;
/// ```
fn extract_archive(archive_path: &Path, dest: &Path) -> Result<()> {
    if is_zip_archive(archive_path) {
        extract_zip(archive_path, dest)
    } else {
        extract_tar_gz(archive_path, dest)
    }
}

/// Extracts a zip archive into `dest`, preserving unix permissions when present.
///
/// # Arguments
///
/// * `archive_path` - Path to the zip archive to read.
/// * `dest` - Destination directory for extracted entries.
///
/// # Returns
///
/// `Ok(())` when extraction succeeds, or an error for invalid archives or I/O failures.
///
/// # Examples
///
/// ```rust,ignore
/// extract_zip(&archive_path, &unpacked)?;
/// ```
fn extract_zip(archive_path: &Path, dest: &Path) -> Result<()> {
    let file = fs::File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|err| Error::Other(format!("invalid zip archive: {err}")))?;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|err| Error::Other(format!("cannot read zip entry: {err}")))?;
        let Some(relative) = entry.enclosed_name() else {
            continue;
        };
        let out_path = dest.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out = fs::File::create(&out_path)?;
        io::copy(&mut entry, &mut out)?;
        drop(out);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Some(mode) = entry.unix_mode() {
                fs::set_permissions(&out_path, fs::Permissions::from_mode(mode))?;
            }
        }
    }
    Ok(())
}

/// Extracts a gzip-compressed tar archive into `dest`.
///
/// # Arguments
///
/// * `archive_path` - Path to the `.tar.gz` archive to read.
/// * `dest` - Destination directory for extracted entries.
///
/// # Returns
///
/// `Ok(())` when extraction succeeds, or an error for invalid archives or I/O failures.
///
/// # Examples
///
/// ```rust,ignore
/// extract_tar_gz(&archive_path, &unpacked)?;
/// ```
fn extract_tar_gz(archive_path: &Path, dest: &Path) -> Result<()> {
    let file = fs::File::open(archive_path)?;
    let decoder = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(decoder);
    archive
        .unpack(dest)
        .map_err(|err| Error::Other(format!("invalid tar.gz archive: {err}")))?;
    Ok(())
}

#[cfg(test)]
fn build_tar_gz(entries: &[(&str, &[u8], Option<u32>)]) -> Result<Vec<u8>> {
    let encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let mut builder = tar::Builder::new(encoder);
    for (path, data, mode) in entries {
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(mode.unwrap_or(0o644));
        header.set_cksum();
        builder
            .append_data(&mut header, *path, *data)
            .map_err(|err| Error::Other(format!("cannot add tar entry: {err}")))?;
    }
    let encoder = builder
        .into_inner()
        .map_err(|err| Error::Other(format!("cannot finish tar: {err}")))?;
    let out = encoder
        .finish()
        .map_err(|err| Error::Other(format!("cannot finish gzip: {err}")))?;
    Ok(out)
}

#[cfg(test)]
fn write_archive(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::{JreRelease, JreProvider};
    use crate::JavaKind;

    struct MockProvider {
        archive: Vec<u8>,
        archive_name: String,
    }

    impl JreProvider for MockProvider {
        fn id(&self) -> &'static str {
            "mock"
        }

        fn label(&self) -> &'static str {
            "Mock Provider"
        }

        /// Builds the mock provider's download URL for a Java major version.
        ///
        /// # Arguments
        ///
        /// * `major` - Requested major Java version.
        /// * `_platform` - Unused target platform.
        ///
        /// # Returns
        ///
        /// A synthetic download URL for the mock archive.
        ///
        /// # Examples
        ///
        /// ```rust,ignore
        /// let url = provider.download_url(21, JrePlatform::current());
        /// ```
        fn download_url(&self, major: u32, _platform: JrePlatform) -> String {
            format!("https://mock.invalid/java-{major}.tar.gz")
        }

        /// Builds mock release metadata for a Java major version.
        ///
        /// # Arguments
        ///
        /// * `major` - Requested major Java version.
        /// * `_platform` - Unused target platform.
        ///
        /// # Returns
        ///
        /// A synthetic [`JreRelease`] pointing at the mock archive.
        ///
        /// # Examples
        ///
        /// ```rust,ignore
        /// let release = provider.resolve(21, JrePlatform::current())?;
        /// ```
        fn resolve(&self, major: u32, _platform: JrePlatform) -> Result<JreRelease> {
            Ok(JreRelease {
                provider_id: self.id().to_string(),
                major,
                version: format!("{major}.0.1"),
                download_url: self.download_url(major, JrePlatform::current()),
                archive_name: self.archive_name.clone(),
                checksum: None,
            })
        }

        /// Writes the mock archive bytes to the destination path.
        ///
        /// # Arguments
        ///
        /// * `_release` - Unused release metadata.
        /// * `dest` - Destination file path for the mock archive.
        ///
        /// # Returns
        ///
        /// `Ok(())` when the archive is written, otherwise an I/O error.
        ///
        /// # Examples
        ///
        /// ```rust,ignore
        /// provider.download(&release, &dest)?;
        /// ```
        fn download(&self, _release: &JreRelease, dest: &Path) -> Result<()> {
            write_archive(dest, &self.archive)
        }
    }

    /// Builds a unique temporary root path for a JRE download test.
    ///
    /// # Arguments
    ///
    /// * `name` - Test-specific prefix used in the temporary directory name.
    ///
    /// # Returns
    ///
    /// A unique temporary directory path under the system temp directory.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let root = temp_root("ok");
    /// ```
    fn temp_root(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "less-jre-dl-{name}-{}-{unique}",
            std::process::id()
        ))
    }

    #[test]
    fn downloads_extracts_and_returns_java_installation() {
        let executable = format!("mock-jre/bin/{}", java_executable_name());
        let data = b"fake-java-binary";
        let archive = build_tar_gz(&[(executable.as_str(), data, Some(0o755))]).unwrap();
        let provider = MockProvider {
            archive,
            archive_name: "mock-jre.tar.gz".into(),
        };
        let root = temp_root("ok");
        let installation = download_jre(&provider, 21, &root, JrePlatform::current()).unwrap();
        assert_eq!(installation.kind, JavaKind::Jre);
        assert!(installation.executable.is_file());
        assert_eq!(
            installation.home,
            root.join("mock").join("java-21")
        );
        assert_eq!(fs::read(&installation.executable).unwrap(), data);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cancelled_download_aborts_without_installing() {
        let executable = format!("mock-jre/bin/{}", java_executable_name());
        let archive = build_tar_gz(&[(executable.as_str(), b"fake", Some(0o755))]).unwrap();
        let provider = MockProvider {
            archive,
            archive_name: "mock-jre.tar.gz".into(),
        };
        let root = temp_root("cancel");
        let cancel = AtomicBool::new(true);
        let err = download_jre_cancellable(
            &provider,
            21,
            &root,
            JrePlatform::current(),
            &cancel,
        );
        assert!(err.is_err());
        assert!(!root.join("mock").join("java-21").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn replaces_previous_installation() {
        let executable = format!("mock-jre/bin/{}", java_executable_name());
        let archive = build_tar_gz(&[(executable.as_str(), b"v1", Some(0o755))]).unwrap();
        let provider = MockProvider {
            archive,
            archive_name: "mock-jre.tar.gz".into(),
        };
        let root = temp_root("replace");
        let first = download_jre(&provider, 17, &root, JrePlatform::current()).unwrap();
        assert_eq!(fs::read(&first.executable).unwrap(), b"v1");
        drop(first);

        let archive = build_tar_gz(&[(executable.as_str(), b"v2", Some(0o755))]).unwrap();
        let provider = MockProvider {
            archive,
            archive_name: "mock-jre.tar.gz".into(),
        };
        let second = download_jre(&provider, 17, &root, JrePlatform::current()).unwrap();
        assert_eq!(fs::read(&second.executable).unwrap(), b"v2");
        let _ = fs::remove_dir_all(&root);
    }
}
