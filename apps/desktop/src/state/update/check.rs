//! Background update checking against GitHub Releases.

use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Mutex};

use less_error::Result as LessResult;
use less_update::{
    DEFAULT_REPO, GitHubReleases, RELEASE_NOTES_ASSET, Release, UpdateTarget, Version,
    aggregate_notes, select_asset,
};
use rune::Tx;

use crate::state::{
    LessState, UpdateAvailableInfo, UpdateJob, UpdateJobKind, UpdateJobOutcome, UpdateStatus,
};

impl LessState {
    /// Starts an update check unless another update job is active.
    ///
    /// # Arguments
    ///
    /// * `tx` - Rune transaction used to arm timers after starting the check.
    ///
    /// # Returns
    ///
    /// Nothing. Starts a background check job when idle and arms timers.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.check_for_updates(&mut tx);
    /// ```
    pub fn check_for_updates(&mut self, tx: &mut Tx) {
        if self.update_job.is_some() {
            return;
        }
        self.start_update_check_job();
        self.arm_timers(tx);
    }

/// Starts a background GitHub Releases update-check job when none is active.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing. Sets the status to checking, spawns a worker thread, and stores the update job handle.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.start_update_check_job();
    /// ```
    pub(crate) fn start_update_check_job(&mut self) {
        if self.update_job.is_some() {
            return;
        }
        self.update_status = UpdateStatus::Checking;
        let api_base = self.update_api_base.clone();
        let current = self.app_version.clone();
        let target = self.update_target.or_else(|| UpdateTarget::current().ok());
        let slot = Arc::new(Mutex::new(None));
        let worker_slot = Arc::clone(&slot);
        std::thread::spawn(move || {
            let outcome = run_check(api_base.as_deref(), &current, target)
                .map(UpdateJobOutcome::Check)
                .map_err(|error| error.to_string());
            if let Ok(mut guard) = worker_slot.lock() {
                *guard = Some(outcome);
            }
        });
        self.update_job = Some(UpdateJob {
            kind: UpdateJobKind::Check,
            info: None,
            result: slot,
            progress: Arc::new(AtomicU32::new(0)),
            cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        });
    }
}

/// Queries releases for the newest stable version and builds update-available metadata.
    ///
    /// # Arguments
    ///
    /// * `api_base` - Optional GitHub API base URL override; uses the default when absent.
    /// * `current` - Current launcher version string to compare against releases.
    /// * `target` - Optional update target for selecting the matching release asset.
    ///
    /// # Returns
    ///
    /// `Ok(Some(info))` when a newer stable release with a matching asset and checksum exists, `Ok(None)` when already up to date, or an error on request/unsupported failures.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let result = run_check(None, "v0.1.0", Some(target));
    /// ```
fn run_check(
    api_base: Option<&str>,
    current: &str,
    target: Option<UpdateTarget>,
) -> LessResult<Option<UpdateAvailableInfo>> {
    let client = match api_base {
        Some(base) => GitHubReleases::with_base_url(DEFAULT_REPO, base),
        None => GitHubReleases::new(DEFAULT_REPO),
    };
    let releases = client.fetch_releases()?;
    let current = Version::parse(current)?;
    let Some(latest) = releases
        .iter()
        .filter(|release| release.is_stable())
        .max_by(|left, right| left.version.cmp(&right.version))
        .cloned()
    else {
        return Ok(None);
    };
    if !latest.version.is_newer_than(&current) {
        return Ok(None);
    }
    let target = target.ok_or_else(|| {
        less_error::Error::Unsupported("auto-update is not supported on this build".into())
    })?;
    let asset = select_asset(&latest, target)?.clone();
    let checksum = client.fetch_checksum(&latest, &asset.name)?;
    let notes = collect_notes(&client, &releases, &current, &latest);
    Ok(Some(UpdateAvailableInfo {
        version: latest.tag.clone(),
        asset,
        checksum,
        notes,
    }))
}

/// Collects and aggregates release notes between the current and latest versions.
    ///
    /// # Arguments
    ///
    /// * `client` - GitHub releases client used to fetch release-note assets.
    /// * `releases` - All fetched releases to filter for versions newer than `current` up to `latest`.
    /// * `current` - Currently installed launcher version.
    /// * `latest` - Latest available release whose version bounds the range.
    ///
    /// # Returns
    ///
    /// Aggregated [`less_update::ReleaseNotes`] for the version range.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let notes = collect_notes(&client, &releases, &current, &latest);
    /// ```
fn collect_notes(
    client: &GitHubReleases,
    releases: &[Release],
    current: &Version,
    latest: &Release,
) -> less_update::ReleaseNotes {
    let mut relevant: Vec<&Release> = releases
        .iter()
        .filter(|release| {
            !release.draft && release.version > *current && release.version <= latest.version
        })
        .collect();
    relevant.sort_by(|left, right| left.version.cmp(&right.version));
    let mut entries = Vec::new();
    for release in relevant {
        if release.asset(RELEASE_NOTES_ASSET).is_some()
            && let Ok(notes) = client.fetch_release_notes(release)
        {
            entries.push((release.version.clone(), notes));
        }
    }
    aggregate_notes(current, &latest.version, &entries)
}
