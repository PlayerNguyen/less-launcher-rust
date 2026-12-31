use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;

use less_core::{Loader, LogLevel};
use less_error::Result;
use less_http_client::HttpClient;
use less_logging::LogFactory;
use less_minecraft::Platform;
use less_paths::AppPaths;

use crate::error::{check_cancelled, is_cancelled};
use crate::loader::{ensure_loader_supported, profile_version_id};
use crate::model::{LaunchPhase, LaunchRequest, LaunchStage, LaunchUpdate};
use crate::plan::resolve_selected_version;
use crate::process::ChildSlot;
use crate::reporter::Reporter;
use crate::runtime::{ensure_java_executable, resolve_java_runtime};

use super::resources::download_resources;
use super::start::launch_game;

/// Runs the launch worker and reports failures through the reporter.
///
/// # Arguments
///
/// * `request` - Launch request describing the instance and launch options.
/// * `tx` - Sender used to emit [`LaunchUpdate`] events to the session.
/// * `cancel` - Shared cancellation flag checked throughout the launch.
/// * `child_slot` - Shared slot storing the spawned child process handle.
///
/// # Returns
///
/// Nothing is returned; progress, logs and terminal status are sent over `tx`.
///
/// # Examples
///
/// ```rust,ignore
/// run_worker(request, tx, cancel, child_slot);
/// ```
pub(super) fn run_worker(
    request: LaunchRequest,
    tx: Sender<LaunchUpdate>,
    cancel: Arc<AtomicBool>,
    child_slot: ChildSlot,
) {
    let mut reporter = Reporter::new(tx.clone(), LaunchPhase::Preparing, LaunchStage::Preparing);
    if let Err(err) = execute_launch(&request, &tx, &cancel, &child_slot, &mut reporter) {
        if is_cancelled(&err) || cancel.load(Ordering::SeqCst) {
            return;
        }
        reporter.failed(format!("[Launcher] Launch failed: {err}"));
    }
}

/// Resolves the version, downloads resources and launches the game for a request.
///
/// # Arguments
///
/// * `request` - Launch request describing the instance, endpoints and launch options.
/// * `tx` - Sender used to forward launch updates to the session.
/// * `cancel` - Shared cancellation flag checked between launch stages.
/// * `child_slot` - Shared slot storing the spawned child process handle.
/// * `reporter` - Reporter receiving phase, stage, log and finish events.
///
/// # Returns
///
/// `Ok(())` when the launch completes or is cancelled, or an error describing the failed stage.
///
/// # Examples
///
/// ```rust,ignore
/// execute_launch(&request, &tx, &cancel, &child_slot, &mut reporter)?;
/// ```
fn execute_launch(
    request: &LaunchRequest,
    tx: &Sender<LaunchUpdate>,
    cancel: &Arc<AtomicBool>,
    child_slot: &ChildSlot,
    reporter: &mut Reporter,
) -> Result<()> {
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    let paths = AppPaths::resolve(request.data_root.as_deref())?;
    let log_factory = LogFactory::new(paths.logs_dir().join("client.log"))?;
    reporter.set_log_factory(Some(log_factory));
    ensure_loader_supported(request.instance.loader)?;
    let client = HttpClient::new();
    let mut platform = request.platform.clone().unwrap_or_else(Platform::current);
    if request.resolution.is_some() {
        platform
            .features
            .insert("has_custom_resolution".to_string(), true);
    }

    let version_id = profile_version_id(&request.instance.version, request.instance.loader);
    reporter.log(
        LogLevel::Info,
        format!("[Launcher] Fetching version manifest and Minecraft {version_id}..."),
    );
    let resolved = match request.instance.loader {
        Loader::Vanilla => resolve_selected_version(
            &client,
            &request.endpoints.manifest_url,
            version_id,
            &platform,
        )?,
        Loader::Fabric => crate::fabric::resolve_fabric_version(
            &client,
            &request.endpoints.manifest_url,
            &request.endpoints.fabric_meta_base_url,
            version_id,
            request.instance.loader_version.as_deref(),
            &platform,
        )?,
        Loader::Forge | Loader::NeoForge => {
            let base = resolve_selected_version(
                &client,
                &request.endpoints.manifest_url,
                version_id,
                &platform,
            )?;
            let java = resolve_java_runtime(
                &client,
                &paths,
                request,
                base.java_major,
                base.java_component.as_deref(),
                cancel,
                reporter,
            )?;
            ensure_java_executable(&java)?;
            crate::modded::resolve_modded_version(
                &client,
                &paths,
                &request.endpoints,
                &java,
                version_id,
                request.instance.loader,
                request.instance.loader_version.as_deref(),
                &platform,
                cancel,
                reporter,
            )?
        }
    };
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    reporter.log(
        LogLevel::Info,
        format!(
            "[Launcher] Resolved Minecraft {} (Java {}, {} libraries)",
            resolved.id,
            resolved.java_major,
            resolved.libraries.len()
        ),
    );

    reporter.set_phase(LaunchPhase::Resources);
    reporter.log(
        LogLevel::Info,
        format!(
            "[Resources] Downloading files under {}...",
            paths.root().display()
        ),
    );
    download_resources(&client, &paths, &resolved, request, cancel, reporter)?;
    launch_game(
        &client,
        &paths,
        request,
        &resolved,
        platform,
        cancel,
        child_slot,
        tx,
        reporter,
    )
}
