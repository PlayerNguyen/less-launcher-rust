use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::mpsc::Sender;

use less_auth::resolve_auth;
use less_core::LogLevel;
use less_error::Result;
use less_http_client::HttpClient;
use less_minecraft::{LaunchOptions, LaunchPaths, Platform, ResolvedVersion};
use less_paths::AppPaths;

use crate::error::check_cancelled;
use crate::model::{LaunchPhase, LaunchRequest, LaunchStage, LaunchUpdate};
use crate::natives::{extract_natives, native_archives};
use crate::process::{ChildSlot, spawn_game};
use crate::reporter::Reporter;
use crate::runtime::{ensure_java_executable, resolve_java_runtime};

/// Resolves Java, extracts natives, authenticates and spawns the Minecraft process.
///
/// # Arguments
///
/// * `client` - HTTP client used to resolve runtime downloads and authentication.
/// * `paths` - Resolved application paths for natives and game directories.
/// * `request` - Launch request describing the instance, auth and launch options.
/// * `resolved` - Resolved Minecraft version used to build the launch command.
/// * `platform` - Target platform metadata injected into launch options.
/// * `cancel` - Shared cancellation flag checked before spawning and while waiting.
/// * `child_slot` - Shared slot storing the spawned child process handle.
/// * `tx` - Sender used by the process monitor to emit launch updates.
/// * `reporter` - Reporter receiving phase, stage, log and finish events.
///
/// # Returns
///
/// `Ok(())` after the game process exits or is cancelled, or an error if setup or spawning fails.
///
/// # Examples
///
/// ```rust,ignore
/// launch_game(&client, &paths, &request, &resolved, platform, &cancel, &child_slot, &tx, &mut reporter)?;
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn launch_game(
    client: &HttpClient,
    paths: &AppPaths,
    request: &LaunchRequest,
    resolved: &ResolvedVersion,
    platform: Platform,
    cancel: &Arc<AtomicBool>,
    child_slot: &ChildSlot,
    tx: &Sender<LaunchUpdate>,
    reporter: &mut Reporter,
) -> Result<()> {
    let java = resolve_java_runtime(
        client,
        paths,
        request,
        resolved.java_major,
        resolved.java_component.as_deref(),
        cancel,
        reporter,
    )?;
    ensure_java_executable(&java)?;
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;

    let archives = native_archives(resolved, paths.root())?;
    let natives_dir = paths.natives_dir(&request.instance.id)?;
    extract_natives(paths, &archives, &natives_dir, cancel, reporter)?;
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;

    let auth = resolve_auth(
        client,
        &request.auth,
        &request.microsoft,
        cancel,
        reporter,
    )?;
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;

    let game_dir = paths.game_dir(&request.instance.id)?;
    fs::create_dir_all(&game_dir)?;
    let launch_paths = LaunchPaths::new(java.clone(), paths.root(), game_dir.clone())
        .with_natives_dir(natives_dir);
    let mut options = LaunchOptions::new(request.instance.version.clone(), launch_paths)
        .with_auth(auth)
        .with_platform(platform)
        .with_ram_mb(request.ram_mb);
    if let Some((width, height)) = request.resolution {
        options = options.with_resolution(width, height);
    }
    options.extra_jvm_args = request.jvm_args.clone();
    options.extra_game_args = request.extra_game_args.clone();
    if crate::legacy_macos::apply(&mut options, paths, resolved)? {
        reporter.log(LogLevel::Info, "[Runtime] Enabled macOS legacy color fix");
    }
    let command = less_minecraft::build_launch_command(resolved, &options)?;

    reporter.set_phase(LaunchPhase::StartingJvm);
    reporter.set_stage(LaunchStage::Starting, true);
    reporter.log(
        LogLevel::Info,
        format!(
            "[JVM] Starting Java {} for {} with -Xmx{}M...",
            resolved.java_major,
            request.instance.name,
            request.ram_mb
        ),
    );
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    let running = spawn_game(
        &command,
        &game_dir,
        child_slot.clone(),
        tx.clone(),
        reporter.game_log(),
    )?;
    if cancel.load(Ordering::SeqCst) {
        // Cancellation raced with spawn: kill/reap quietly without reporting Running.
        let _ = running.wait(cancel.clone());
        return Ok(());
    }

    reporter.set_phase(LaunchPhase::Running);
    reporter.started(format!(
        "[Client] Minecraft {} ({}) launched successfully!",
        request.instance.version, request.instance.loader
    ));
    reporter.set_stage(LaunchStage::Running, true);

    match running.wait(cancel.clone())? {
        Some(exit) => {
            let level = if exit.success {
                LogLevel::Info
            } else {
                LogLevel::Warn
            };
            reporter.finished(
                LaunchPhase::Idle,
                level,
                format!("[Process] Minecraft {}.", exit.describe()),
            );
        }
        None => {
            // Cancelled: stop() already reported Idle to the UI.
        }
    }
    Ok(())
}
