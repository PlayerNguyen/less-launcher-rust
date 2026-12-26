use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32};
use std::sync::{Arc, Mutex};

use less_update::{ReleaseAsset, ReleaseNotes};

/// Resolved update candidate ready to download and install.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateAvailableInfo {
    /// Display version, for example `v0.2.0`.
    pub version: String,
    /// Selected archive asset for this platform.
    pub asset: ReleaseAsset,
    /// Expected SHA-256 of the archive.
    pub checksum: String,
    /// Aggregated release notes for all versions between current and target.
    pub notes: ReleaseNotes,
}

/// Visible auto-update state shared by the titlebar and settings UI.
#[derive(Clone, Debug, PartialEq)]
pub enum UpdateStatus {
    /// No check has run in this session.
    Idle,
    /// A background check is running.
    Checking,
    /// The current version is the latest stable release.
    UpToDate,
    /// A newer release is available.
    Available(UpdateAvailableInfo),
    /// The update archive is downloading with a normalized 0..1 progress value.
    Downloading { progress: f32 },
    /// Verifying the downloaded archive and preparing the install.
    Verifying,
    /// Swapping the running build with the downloaded one.
    Installing,
    /// The new build was launched and the old process should exit.
    Restarting,
    /// The last check or update attempt failed.
    Failed(String),
}

/// Kind of background update worker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateJobKind {
    Check,
    Download,
}

/// Result produced by a background update worker.
pub enum UpdateJobOutcome {
    Check(Option<UpdateAvailableInfo>),
    Download(PathBuf),
}

/// Running background update worker tracked by the UI state.
pub struct UpdateJob {
    pub kind: UpdateJobKind,
    pub info: Option<UpdateAvailableInfo>,
    pub result: Arc<Mutex<Option<Result<UpdateJobOutcome, String>>>>,
    pub progress: Arc<AtomicU32>,
    pub cancel: Arc<AtomicBool>,
}
