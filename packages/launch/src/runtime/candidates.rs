use std::path::PathBuf;

use less_core::LogLevel;
use less_paths::AppPaths;

use crate::model::LaunchRequest;
use crate::reporter::Reporter;

use super::java::{existing_component_runtime, java_major_for_executable};
use super::selection::component_for_major;

pub(super) fn find_preferred_java(
    paths: &AppPaths,
    request: &LaunchRequest,
    required_major: u32,
    java_component: Option<&str>,
    reporter: &Reporter,
) -> Option<PathBuf> {
    if let Some(path) = &request.java_path {
        if path.is_file() {
            let detected = java_major_for_executable(path);
            if detected.is_none() || detected == Some(required_major) {
                reporter.log(
                    LogLevel::Info,
                    format!("[Runtime] Using configured Java at {}", path.display()),
                );
                return Some(path.clone());
            }
            reporter.log(
                LogLevel::Warn,
                format!(
                    "[Runtime] Configured Java is major {}, Minecraft requires Java {required_major}; looking for Java {required_major} instead",
                    detected.unwrap_or_default()
                ),
            );
        }
    }

    if request.verify_every_launch {
        // Re-verification mode: skip AppData runtime shortcuts so official file hashes are checked.
        if let Some(found) = less_jre::find_java_for_major(required_major) {
            reporter.log(
                LogLevel::Info,
                format!(
                    "[Runtime] Found system Java {required_major} at {}",
                    found.display()
                ),
            );
            return Some(found);
        }
    } else {
        if let Some(component) = java_component.filter(|component| !component.trim().is_empty()) {
            if let Some(existing) = existing_component_runtime(paths, component) {
                reporter.log(
                    LogLevel::Info,
                    format!(
                        "[Runtime] Using installed Java {required_major} at {}",
                        existing.display()
                    ),
                );
                return Some(existing);
            }
        }
        if let Some(component) = component_for_major(required_major)
            && let Some(existing) = existing_component_runtime(paths, component)
        {
            reporter.log(
                LogLevel::Info,
                format!(
                    "[Runtime] Using installed Java {required_major} at {}",
                    existing.display()
                ),
            );
            return Some(existing);
        }

        let runtime_root = paths.runtime_dir();
        if let Some(found) = less_jre::scan_java_roots(std::slice::from_ref(&runtime_root))
            .into_iter()
            .find(|installation| installation.major == Some(required_major))
            .map(|installation| installation.executable)
        {
            reporter.log(
                LogLevel::Info,
                format!(
                    "[Runtime] Found managed Java {required_major} at {}",
                    found.display()
                ),
            );
            return Some(found);
        }
        if let Some(found) = less_jre::find_java_for_major(required_major) {
            reporter.log(
                LogLevel::Info,
                format!(
                    "[Runtime] Found system Java {required_major} at {}",
                    found.display()
                ),
            );
            return Some(found);
        }
    }
    None
}
