//! Polling background update jobs and scheduling automatic checks.

use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use less_update::{UpdateTarget, cleanup_stale_backup};
use rune::Tx;

use crate::state::{LessState, UpdateJobKind, UpdateJobOutcome, UpdateStatus, take_worker_result};

impl LessState {
    /// Advances update jobs and triggers scheduled checks. Returns true when visible state changed.
    ///
    /// # Arguments
    ///
    /// * `tx` - The rune transaction associated with the current UI update.
    ///
    /// # Returns
    ///
    /// `true` when update status or job state changed visibly, otherwise `false`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dirty = state.poll_update(tx);
    /// ```
    pub(crate) fn poll_update(&mut self, tx: &mut Tx) -> bool {
        let mut dirty = false;
        if let Some(job) = &self.update_job
            && job.kind == UpdateJobKind::Download
        {
            let progress = f32::from_bits(job.progress.load(Ordering::Relaxed));
            if let UpdateStatus::Downloading { progress: current } = &mut self.update_status
                && (*current - progress).abs() > f32::EPSILON
            {
                *current = progress;
                dirty = true;
            }
        }
        let result = self
            .update_job
            .as_ref()
            .and_then(|job| take_worker_result(&job.result));
        if let Some(outcome) = result {
            let job = self.update_job.take().expect("job checked above");
            if job.kind == UpdateJobKind::Check {
                self.app_config.updates.last_checked_at = Some(unix_now());
                self.save_app_config();
            }
            match (job.kind, outcome) {
                (UpdateJobKind::Check, Ok(UpdateJobOutcome::Check(Some(info)))) => {
                    self.update_status = UpdateStatus::Available(info);
                }
                (UpdateJobKind::Check, Ok(UpdateJobOutcome::Check(None))) => {
                    self.update_status = UpdateStatus::UpToDate;
                }
                (UpdateJobKind::Check, Err(error)) => {
                    self.update_status = UpdateStatus::Failed(error);
                }
                (UpdateJobKind::Download, Ok(UpdateJobOutcome::Download(path))) => {
                    self.finish_update_download(job.info, path);
                }
                (UpdateJobKind::Download, Err(error)) => {
                    self.restore_available_after_failure(job.info, &error);
                }
                _ => {}
            }
            dirty = true;
        }
        if self.update_check_delay_secs() == Some(0) {
            self.start_update_check_job();
            dirty = true;
        }
        let _ = tx;
        dirty
    }

    /// Seconds until the next automatic update check, or `None` when disabled/inactive.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `Some(seconds)` until the next check is due, or `None` when checks are disabled or a job is running.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if state.update_check_delay_secs() == Some(0) {
    ///     state.start_update_check_job();
    /// }
    /// ```
    pub(crate) fn update_check_delay_secs(&self) -> Option<u64> {
        if !self.onboarded
            || !self.real_update
            || !self.app_config.updates.auto_check
            || self.update_job.is_some()
        {
            return None;
        }
        let interval = u64::from(self.app_config.updates.check_interval_hours.max(1)) * 3600;
        let due = match self.app_config.updates.last_checked_at {
            Some(last) => last.saturating_add(interval),
            None => 0,
        };
        Some(due.saturating_sub(unix_now()))
    }

    /// Removes leftover `.old` backups from a previous self-update.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; stale backup files for the current executable are removed on a best-effort basis.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.cleanup_update_backups();
    /// ```
    pub(crate) fn cleanup_update_backups(&self) {
        let target = self.update_target.or_else(|| UpdateTarget::current().ok());
        if let (Some(target), Ok(exe)) = (target, std::env::current_exe()) {
            cleanup_stale_backup(&exe, target);
        }
    }
}

/// Returns the current Unix timestamp in seconds.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The number of seconds since the Unix epoch, or `0` if the system clock is before the epoch.
///
/// # Examples
///
/// ```rust,ignore
/// let now = unix_now();
/// assert!(now > 0);
/// ```
fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}
