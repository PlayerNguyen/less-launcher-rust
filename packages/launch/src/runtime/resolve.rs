use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use less_core::LogLevel;
use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_paths::AppPaths;

use crate::error::check_cancelled;
use crate::model::{LaunchRequest, LaunchStage};
use crate::reporter::Reporter;

use super::adoptium::install_adoptium_runtime;
use super::candidates::find_preferred_java;
use super::official::install_official_runtime;

/// Resolves the Java executable to use for a launch requiring `required_major`.
pub fn resolve_java_runtime(
    client: &HttpClient,
    paths: &AppPaths,
    request: &LaunchRequest,
    required_major: u32,
    java_component: Option<&str>,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<PathBuf> {
    reporter.set_stage(LaunchStage::Preparing, true);
    reporter.log(
        LogLevel::Info,
        format!("[Runtime] Preparing Java {required_major}..."),
    );

    if let Some(existing) = find_preferred_java(
        paths,
        request,
        required_major,
        java_component,
        reporter,
    ) {
        return Ok(existing);
    }

    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    let official = install_official_runtime(
        client,
        paths,
        request,
        required_major,
        java_component,
        request.verify_every_launch,
        cancel,
        reporter,
    );
    match official {
        Ok(Some(path)) => Ok(path),
        Ok(None) => {
            reporter.log(
                LogLevel::Warn,
                "[Runtime] Official runtime unavailable; falling back to Adoptium",
            );
            install_adoptium_runtime(client, paths, request, required_major, cancel, reporter)
        }
        Err(official_error) => {
            reporter.log(
                LogLevel::Warn,
                format!(
                    "[Runtime] Official runtime download failed ({official_error}); trying Adoptium fallback"
                ),
            );
            match install_adoptium_runtime(client, paths, request, required_major, cancel, reporter)
            {
                Ok(path) => Ok(path),
                Err(adoptium_error) => Err(Error::Other(format!(
                    "could not prepare Java {required_major}: official Mojang runtime failed ({official_error}); Adoptium fallback failed ({adoptium_error})"
                ))),
            }
        }
    }
}
