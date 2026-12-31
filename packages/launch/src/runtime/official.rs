use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use less_core::LogLevel;
use less_error::Result;
use less_http_client::HttpClient;
use less_paths::AppPaths;

use crate::error::check_cancelled;
use crate::model::LaunchRequest;
use crate::reporter::Reporter;

use super::install::install_prepared_manifest;
use super::java::existing_component_runtime;
use super::manifest::prepare_manifest;
use super::selection::{runtime_platform_candidates, select_runtime_product};
use super::types::{RuntimeManifest, RuntimeProduct};

/// Resolves, downloads, and installs the official Mojang runtime for a required Java major.
///
/// # Arguments
///
/// * `client` - HTTP client used to fetch the runtime catalog and manifest.
/// * `paths` - Application paths used to locate the runtime installation directory.
/// * `request` - Launch request containing endpoints and verification settings.
/// * `required_major` - Required Java major version.
/// * `component` - Optional preferred runtime component name.
/// * `verify_every_launch` - Whether to re-verify an existing installation on every launch.
/// * `cancel` - Cancellation flag checked before downloading.
/// * `reporter` - Reporter used to emit progress logs.
///
/// # Returns
///
/// `Ok(Some(path))` with the installed Java executable, `Ok(None)` when no official runtime is
/// available for the platform or Java version, or an error on download or installation failure.
///
/// # Examples
///
/// ```rust,ignore
/// let java = install_official_runtime(
///     &client, &paths, &request, 21, None, false, &cancel, &mut reporter,
/// )?;
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn install_official_runtime(
    client: &HttpClient,
    paths: &AppPaths,
    request: &LaunchRequest,
    required_major: u32,
    component: Option<&str>,
    verify_every_launch: bool,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<Option<PathBuf>> {
    let platform_candidates = runtime_platform_candidates();
    let Some(primary_platform) = platform_candidates.first().copied() else {
        return Ok(None);
    };
    reporter.log(
        LogLevel::Info,
        format!("[Runtime] Resolving official Minecraft runtime for Java {required_major}..."),
    );
    let catalog_url = &request.endpoints.java_runtime_manifest_url;
    let catalog: HashMap<String, HashMap<String, Vec<RuntimeProduct>>> =
        client.get_json_verified(catalog_url, None, None)?;
    let Some(selection) = select_runtime_product(
        &catalog,
        &platform_candidates,
        component,
        required_major,
    ) else {
        reporter.log(
            LogLevel::Warn,
            format!(
                "[Runtime] Official runtime catalog has no component for Java {required_major} on {primary_platform}"
            ),
        );
        return Ok(None);
    };
    if selection.platform_key != primary_platform {
        reporter.log(
            LogLevel::Warn,
            format!(
                "[Runtime] No native Java {required_major} runtime for {primary_platform}; using {} runtime (x86_64 emulation/Rosetta 2 required on Apple Silicon)",
                selection.platform_key
            ),
        );
    }
    let component = selection.component;
    let product = selection.product;
    if !verify_every_launch
        && let Some(existing) = existing_component_runtime(paths, &component)
    {
        reporter.log(
            LogLevel::Info,
            format!("[Runtime] Using installed Java {required_major} at {}", existing.display()),
        );
        return Ok(Some(existing));
    }
    let version_label = product
        .version
        .as_ref()
        .map(|version| version.name.clone())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| component.clone());
    reporter.log(
        LogLevel::Info,
        format!(
            "[Runtime] Downloading Java {required_major} runtime ({component} {version_label})..."
        ),
    );
    let manifest: RuntimeManifest = client.get_json_verified(
        &product.manifest.url,
        product.manifest.sha1.as_deref(),
        product.manifest.size,
    )?;
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;

    let prepared = prepare_manifest(paths, &component, &manifest, reporter)?;
    let executable = install_prepared_manifest(
        client,
        paths,
        prepared,
        verify_every_launch,
        cancel,
        reporter,
    )?;
    reporter.log(
        LogLevel::Info,
        format!(
            "[Runtime] Installed Java {required_major} at {}",
            executable.display()
        ),
    );
    Ok(Some(executable))
}
