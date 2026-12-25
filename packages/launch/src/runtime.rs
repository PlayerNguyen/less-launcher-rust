//! Java runtime resolution and downloading under `<root>/runtime`.
//!
//! Uses the active profile's Java executable when it exists and matches the version's required
//! major, otherwise finds an installed runtime of that major or downloads one from the configured
//! JRE provider into `<root>/runtime/<provider>/java-<major>`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use less_core::LogLevel;
use less_error::{Error, Result};
use less_jre::{Adoptium, JrePlatform, JreProvider};

use crate::download::{HttpClient, download_url_verified};
use crate::error::check_cancelled;
use crate::model::{LaunchRequest, LaunchStage};
use crate::paths::AppPaths;
use crate::reporter::Reporter;

/// Detected major version of an explicit Java executable, if metadata exposes it.
///
/// Follows symlinks (for example `/usr/bin/java` -> `/usr/lib/jvm/java-21/bin/java`) so the
/// required major version check sees the real runtime's `release` file or path name.
fn java_major_for_executable(path: &Path) -> Option<u32> {
    let candidates = [path.to_path_buf(), std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())];
    for candidate in candidates {
        if let Some(home) = candidate.parent().and_then(Path::parent)
            && let Some(major) = less_jre::inspect_java_home(home).and_then(|installation| installation.major)
        {
            return Some(major);
        }
    }
    None
}

/// Resolves the Java executable to use for a launch requiring `required_major`.
pub fn resolve_java_runtime(
    client: &HttpClient,
    paths: &AppPaths,
    request: &LaunchRequest,
    required_major: u32,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<PathBuf> {
    reporter.set_stage(LaunchStage::Preparing, true);
    reporter.log(
        LogLevel::Info,
        format!("[Runtime] Preparing Java {required_major}..."),
    );

    if let Some(path) = &request.java_path {
        if path.is_file() {
            let detected = java_major_for_executable(path);
            if detected.is_none() || detected == Some(required_major) {
                reporter.log(
                    LogLevel::Info,
                    format!("[Runtime] Using configured Java at {}", path.display()),
                );
                return Ok(path.clone());
            }
            reporter.log(
                LogLevel::Warn,
                format!(
                    "[Runtime] Configured Java is major {}, Minecraft requires Java {required_major}",
                    detected.unwrap_or_default()
                ),
            );
        }
    }

    let runtime_root = paths.runtime_dir();
    if let Some(found) = less_jre::find_java_for_major_in(required_major, std::slice::from_ref(&runtime_root)) {
        reporter.log(
            LogLevel::Info,
            format!("[Runtime] Found installed Java {required_major} at {}", found.display()),
        );
        return Ok(found);
    }

    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    reporter.log(
        LogLevel::Info,
        format!("[Runtime] Downloading Java {required_major} runtime..."),
    );
    let provider = Adoptium::with_base_url(&request.endpoints.adoptium_api_base_url);
    let release = provider.resolve(required_major, JrePlatform::current())?;
    let archive = paths.scratch_path(&format!("jre-{required_major}")).with_extension("archive");
    let result = (|| -> Result<PathBuf> {
        download_url_verified(
            client,
            &archive,
            &release.download_url,
            None,
            release.checksum.as_deref(),
            cancel,
            reporter,
        )?;
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        reporter.set_stage(LaunchStage::Extracting, true);
        reporter.emit(true);
        let installation = less_jre::install_jre_archive(
            &archive,
            required_major,
            provider.id(),
            &paths.runtime_dir(),
            &paths.cache_tmp_dir(),
            Some(cancel),
        )?;
        reporter.set_stage(LaunchStage::Installing, true);
        reporter.emit(true);
        reporter.log(
            LogLevel::Info,
            format!(
                "[Runtime] Installed Java {required_major} at {}",
                installation.executable.display()
            ),
        );
        Ok(installation.executable)
    })();
    let _ = fs::remove_file(&archive);
    result
}

/// Checks that a Java executable exists, returning a clear error when missing.
pub fn ensure_java_executable(path: &Path) -> Result<()> {
    if path.is_file() {
        Ok(())
    } else {
        Err(Error::NotFound(format!(
            "Java executable {} (set it in Settings or download a runtime)",
            path.display()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use less_core::seed_instances;

    #[test]
    fn picks_installed_runtime_matching_required_major_when_explicit_mismatches() {
        let root = std::env::temp_dir().join(format!(
            "less-launch-runtime-major-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let paths = AppPaths::from_root(&root).unwrap();
        let old_bin = root.join("other/bin");
        fs::create_dir_all(&old_bin).unwrap();
        let old_java = old_bin.join(less_jre::java_executable_name());
        fs::write(&old_java, b"old").unwrap();
        fs::write(root.join("other/release"), "JAVA_VERSION=\"21.0.1\"\n").unwrap();

        let runtime_bin = root.join("runtime/adoptium/java-25/bin");
        fs::create_dir_all(&runtime_bin).unwrap();
        let runtime_java = runtime_bin.join(less_jre::java_executable_name());
        fs::write(&runtime_java, b"new").unwrap();
        fs::write(
            root.join("runtime/adoptium/java-25/release"),
            "JAVA_VERSION=\"25.0.1\"\n",
        )
        .unwrap();

        let instance = seed_instances().remove(0);
        let request = LaunchRequest::new(instance, crate::LaunchAuth::offline("Steve", "uuid"))
            .with_java_path(&old_java);
        let cancel = AtomicBool::new(false);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut reporter =
            Reporter::new(tx, crate::LaunchPhase::Preparing, LaunchStage::Preparing);
        let resolved =
            resolve_java_runtime(&HttpClient::new(), &paths, &request, 25, &cancel, &mut reporter)
                .unwrap();
        assert_eq!(resolved, runtime_java);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn uses_explicit_fake_java_without_network() {
        let root = std::env::temp_dir().join(format!(
            "less-launch-runtime-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let paths = AppPaths::from_root(&root).unwrap();
        let java_dir = root.join("fake-jdk/bin");
        fs::create_dir_all(&java_dir).unwrap();
        let java = java_dir.join(less_jre::java_executable_name());
        fs::write(&java, b"#!/bin/sh\nexit 0\n").unwrap();
        let instance = seed_instances().remove(0);
        let request = LaunchRequest::new(instance, crate::LaunchAuth::offline("Steve", "uuid"))
            .with_java_path(&java);
        let cancel = AtomicBool::new(false);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut reporter =
            Reporter::new(tx, crate::LaunchPhase::Preparing, LaunchStage::Preparing);
        let resolved =
            resolve_java_runtime(&HttpClient::new(), &paths, &request, 21, &cancel, &mut reporter)
                .unwrap();
        assert_eq!(resolved, java);
        let _ = fs::remove_dir_all(&root);
    }
}
