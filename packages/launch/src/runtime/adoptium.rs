use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use less_core::LogLevel;
use less_error::Result;
use less_http_client::HttpClient;
use less_jre::{Adoptium, JrePlatform, JreProvider};
use less_paths::AppPaths;

use crate::download::download_url_verified;
use crate::error::check_cancelled;
use crate::model::{LaunchRequest, LaunchStage};
use crate::reporter::Reporter;

/// Downloads and installs a matching Adoptium Java runtime for the required major version.
///
/// # Arguments
///
/// * `client` - HTTP client used to download the runtime archive.
/// * `paths` - Application paths for scratch, runtime and cache directories.
/// * `request` - Launch request supplying endpoint overrides.
/// * `required_major` - Required Java feature version, such as `17` or `21`.
/// * `cancel` - Cancellation flag checked before installing.
/// * `reporter` - Reporter receiving log lines and stage updates.
///
/// # Returns
///
/// The path to the installed Java executable, or an error if resolution, download or
/// installation fails.
///
/// # Examples
///
/// ```rust,ignore
/// let java = install_adoptium_runtime(&client, &paths, &request, 21, &cancel, &mut reporter)?;
/// ```
pub(super) fn install_adoptium_runtime(
    client: &HttpClient,
    paths: &AppPaths,
    request: &LaunchRequest,
    required_major: u32,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<PathBuf> {
    reporter.log(
        LogLevel::Info,
        format!("[Runtime] Downloading Java {required_major} runtime from Adoptium..."),
    );
    let provider = Adoptium::with_base_url(&request.endpoints.adoptium_api_base_url);
    let release = provider.resolve(required_major, JrePlatform::current())?;
    let archive = paths
        .scratch_path(&format!("jre-{required_major}"))
        .with_extension("archive");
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
