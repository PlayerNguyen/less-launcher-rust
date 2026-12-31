//! Legacy macOS color fix for pre-1.6 Minecraft versions.
//!
//! Versions before 1.6 embed LWJGL 2's `AWTGLCanvas` in a Java AWT frame. On Apple Silicon macOS,
//! that compositing path swaps the red and blue channels, so the launcher ships a small
//! LaunchWrapper tweaker that moves the game to LWJGL's native window instead. The tweaker jar is
//! embedded in the binary and extracted under `<root>/cache/legacy-color-fix`.

use std::fs;
use std::path::PathBuf;

use less_error::Result;
use less_minecraft::{LaunchOptions, ResolvedVersion};
use less_paths::AppPaths;

const AGENT_JAR: &[u8] = include_bytes!("../assets/less-legacy-color-fix.jar");
const AGENT_FILE: &str = "less-legacy-color-fix.jar";
const TWEAKER_CLASS: &str = "less.legacyfix.LegacyColorTweaker";
const LEGACY_LAUNCHER_CLASS: &str = "net.minecraft.launchwrapper.Launch";

/// Reports whether the host is an Apple Silicon Mac where the AWT compositing bug occurs.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// `true` when compiled for macOS arm64, otherwise `false`.
///
/// # Examples
///
/// ```rust,ignore
/// assert!(host_supported() || !cfg!(target_os = "macos"));
/// ```
fn host_supported() -> bool {
    cfg!(all(target_os = "macos", target_arch = "aarch64"))
}

/// Decides whether a resolved version needs the legacy macOS color fix.
///
/// # Arguments
///
/// * `resolved` - Resolved version whose asset index, main class and launch arguments are checked.
/// * `supported` - Whether the host platform supports the fix.
///
/// # Returns
///
/// `true` when the host is supported, the version uses the pre-1.6 asset index and LaunchWrapper
/// without its own tweaker class, otherwise `false`.
///
/// # Examples
///
/// ```rust,ignore
/// let needed = should_apply(&resolved, true);
/// ```
fn should_apply(resolved: &ResolvedVersion, supported: bool) -> bool {
    supported
        && resolved.assets == "pre-1.6"
        && resolved.main_class == LEGACY_LAUNCHER_CLASS
        && !resolved
            .minecraft_arguments
            .as_deref()
            .is_some_and(|args| args.contains("tweakClass"))
}

/// Extracts the embedded tweaker jar and wires it into the launch options.
///
/// # Arguments
///
/// * `options` - Launch options receiving the jar on the classpath and the `--tweakClass` pair.
/// * `paths` - Application paths used to locate the cache directory for the extracted jar.
///
/// # Returns
///
/// `Ok(())` when the jar is present on disk and the options have been updated, or an I/O error if
/// the cache directory or jar cannot be written.
///
/// # Examples
///
/// ```rust,ignore
/// attach_agent(&mut options, &paths)?;
/// ```
fn attach_agent(options: &mut LaunchOptions, paths: &AppPaths) -> Result<()> {
    let dir = paths.root().join("cache").join("legacy-color-fix");
    let jar: PathBuf = dir.join(AGENT_FILE);
    if fs::read(&jar).ok().as_deref() != Some(AGENT_JAR) {
        fs::create_dir_all(&dir)?;
        fs::write(&jar, AGENT_JAR)?;
    }
    options.extra_classpath.push(jar);
    options.extra_game_args.push("--tweakClass".to_string());
    options.extra_game_args.push(TWEAKER_CLASS.to_string());
    Ok(())
}

/// Applies the legacy macOS color fix to a launch when this host and version need it.
///
/// # Arguments
///
/// * `options` - Launch options that may receive the tweaker jar and game arguments.
/// * `paths` - Application paths used to cache the embedded tweaker jar.
/// * `resolved` - Resolved version used to detect affected pre-1.6 launches.
///
/// # Returns
///
/// `Ok(true)` when the fix was attached to `options`, `Ok(false)` when the launch is unaffected,
/// or an I/O error when the tweaker jar cannot be extracted.
///
/// # Examples
///
/// ```rust,ignore
/// let applied = apply(&mut options, &paths, &resolved)?;
/// ```
pub(crate) fn apply(
    options: &mut LaunchOptions,
    paths: &AppPaths,
    resolved: &ResolvedVersion,
) -> Result<bool> {
    if !should_apply(resolved, host_supported()) {
        return Ok(false);
    }
    attach_agent(options, paths)?;
    Ok(true)
}

#[cfg(test)]
#[path = "test_legacy_macos.rs"]
mod tests;
