//! Installing downloaded update archives and relaunching the new build.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use less_error::Result;

use crate::asset::UpdateTarget;

mod extract;
mod swap;

use swap::{backup_path, find_extracted_app, find_macos_bundle, replace_path};

/// Extracts `archive` into `staging_dir` and swaps it over the running executable or app bundle.
///
/// Returns the path to launch for the new build. The caller should spawn it and exit.
pub fn install_update(
    archive: &Path,
    current_exe: &Path,
    staging_dir: &Path,
    target: UpdateTarget,
) -> Result<PathBuf> {
    let _ = fs::remove_dir_all(staging_dir);
    fs::create_dir_all(staging_dir)?;
    match target {
        UpdateTarget::WindowsX64 => install_windows(archive, current_exe, staging_dir),
        UpdateTarget::MacOsUniversal => install_macos(archive, current_exe, staging_dir),
    }
}

/// Removes a leftover `.old` backup from a previous update for the running executable.
pub fn cleanup_stale_backup(current_exe: &Path, target: UpdateTarget) {
    let backup = match target {
        UpdateTarget::WindowsX64 => backup_path(current_exe),
        UpdateTarget::MacOsUniversal => match find_macos_bundle(current_exe) {
            Ok(bundle) => backup_path(&bundle),
            Err(_) => return,
        },
    };
    if backup.is_dir() {
        let _ = fs::remove_dir_all(backup);
    } else {
        let _ = fs::remove_file(backup);
    }
}

/// Spawns the newly installed build (`launch_path` is the executable or the macOS app bundle).
pub fn launch_installed(launch_path: &Path, target: UpdateTarget) -> Result<()> {
    match target {
        UpdateTarget::WindowsX64 => {
            Command::new(launch_path).spawn()?;
        }
        UpdateTarget::MacOsUniversal => {
            let bundle = find_macos_bundle(launch_path)?;
            Command::new("open").arg("-n").arg(bundle).spawn()?;
        }
    }
    Ok(())
}

fn install_windows(archive: &Path, current_exe: &Path, staging_dir: &Path) -> Result<PathBuf> {
    let extracted = extract::extract_entry(archive, "less-launcher.exe", staging_dir)?;
    let backup = backup_path(current_exe);
    let _ = fs::remove_file(&backup);
    if current_exe.exists() {
        fs::rename(current_exe, &backup)?;
    }
    match fs::copy(&extracted, current_exe) {
        Ok(_) => Ok(current_exe.to_path_buf()),
        Err(error) => {
            let _ = fs::rename(&backup, current_exe);
            Err(error.into())
        }
    }
}

fn install_macos(archive: &Path, current_exe: &Path, staging_dir: &Path) -> Result<PathBuf> {
    extract::extract_zip(archive, staging_dir)?;
    let new_bundle = find_extracted_app(staging_dir)?;
    let current_bundle = find_macos_bundle(current_exe)?;
    let backup = backup_path(&current_bundle);
    let _ = remove_any(&backup);
    if current_bundle.exists() {
        fs::rename(&current_bundle, &backup)?;
    }
    match replace_path(&new_bundle, &current_bundle) {
        Ok(()) => Ok(current_bundle.join("Contents/MacOS/less-launcher")),
        Err(error) => {
            let _ = replace_path(&backup, &current_bundle);
            Err(error)
        }
    }
}

fn remove_any(path: &Path) -> std::io::Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path)
    } else if path.exists() {
        fs::remove_file(path)
    } else {
        Ok(())
    }
}

#[cfg(test)]
#[path = "test_apply.rs"]
mod tests;
