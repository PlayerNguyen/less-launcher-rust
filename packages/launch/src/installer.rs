//! Headless Forge/NeoForge installer download and execution.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use less_core::{Loader, LogLevel};
use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_minecraft::{DownloadTask, Platform, ResolvedVersion, VersionDetails};
use less_paths::{AppPaths, safe_join};

use crate::download::download_task;
use crate::error::{CANCELLED_MESSAGE, check_cancelled, io_context};
use crate::model::LaunchStage;
use crate::profile::resolve_profile_with_parent;
use crate::reporter::Reporter;

pub struct InstallerSpec {
    pub loader: Loader,
    pub version_id: String,
    pub installer_url: String,
    pub cache_name: String,
}

pub fn install_and_resolve(
    client: &HttpClient,
    paths: &AppPaths,
    spec: &InstallerSpec,
    java: &Path,
    manifest_url: &str,
    platform: &Platform,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<ResolvedVersion> {
    let json_rel = format!("versions/{0}/{0}.json", spec.version_id);
    let json_path = safe_join(paths.root(), &json_rel)?;
    if !json_path.is_file() {
        ensure_launcher_profiles(paths.root())?;
        let installer = download_installer(client, paths, spec, cancel, reporter)?;
        reporter.log(
            LogLevel::Info,
            format!("[{}] Running installer {}...", spec.loader, spec.version_id),
        );
        run_installer(java, &installer, paths, spec, cancel)?;
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    }
    if !json_path.is_file() {
        return Err(Error::NotFound(format!(
            "{} installer did not create {}",
            spec.loader,
            json_path.display()
        )));
    }
    let text = fs::read_to_string(&json_path)
        .map_err(|err| io_context("cannot read installed version metadata", &json_path, &err))?;
    let profile: VersionDetails = serde_json::from_str(&text)?;
    resolve_profile_with_parent(client, manifest_url, profile, platform)
}

fn ensure_launcher_profiles(root: &Path) -> Result<()> {
    fs::create_dir_all(root)?;
    let path = root.join("launcher_profiles.json");
    if !path.is_file() {
        fs::write(&path, b"{\"profiles\":{}}\n")?;
    }
    Ok(())
}

fn download_installer(
    client: &HttpClient,
    paths: &AppPaths,
    spec: &InstallerSpec,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<std::path::PathBuf> {
    let sha_url = format!("{}.sha1", spec.installer_url);
    let sidecar = client.get_text(&sha_url)?;
    let sha1 = sidecar.split_whitespace().next().unwrap_or("").to_string();
    if sha1.len() != 40 || !sha1.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(Error::InvalidInput(format!(
            "invalid installer checksum from {sha_url}"
        )));
    }
    let relative = format!("cache/tmp/{}", spec.cache_name);
    let task = DownloadTask {
        path: relative.clone(),
        url: spec.installer_url.clone(),
        sha1: Some(sha1),
        size: None,
    };
    reporter.set_stage(LaunchStage::Downloading, false);
    download_task(client, paths, &task, cancel, true, reporter)?;
    safe_join(paths.root(), &relative)
}

fn run_installer(
    java: &Path,
    installer: &Path,
    paths: &AppPaths,
    spec: &InstallerSpec,
    cancel: &AtomicBool,
) -> Result<()> {
    let logs = paths.logs_dir();
    fs::create_dir_all(&logs)?;
    let log_path = logs.join(format!("loader-install-{}.log", spec.version_id));
    let log = fs::File::create(&log_path)?;
    let stderr = log.try_clone()?;
    let mut child = Command::new(java)
        .arg("-jar")
        .arg(installer)
        .arg("--installClient")
        .arg(paths.root())
        .current_dir(paths.root())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(stderr))
        .spawn()
        .map_err(|err| io_context("cannot start installer with", java, &err))?;
    loop {
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error::Other(CANCELLED_MESSAGE.to_string()));
        }
        if let Some(status) = child.try_wait()? {
            if status.success() {
                return Ok(());
            }
            let tail = fs::read_to_string(&log_path).unwrap_or_default();
            let tail: String = tail.chars().rev().take(1200).collect::<String>().chars().rev().collect();
            return Err(Error::Other(format!(
                "{} installer exited with {status}: {tail}",
                spec.loader
            )));
        }
        thread::sleep(Duration::from_millis(100));
    }
}
