//! Polling background update jobs and scheduling automatic checks.

use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use less_update::{UpdateTarget, cleanup_stale_backup};
use rune::Tx;

use crate::state::{LessState, UpdateJobKind, UpdateJobOutcome, UpdateStatus, take_worker_result};

impl LessState {
    /// Advances update jobs and triggers scheduled checks. Returns true when visible state changed.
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
    pub(crate) fn cleanup_update_backups(&self) {
        let target = self.update_target.or_else(|| UpdateTarget::current().ok());
        if let (Some(target), Ok(exe)) = (target, std::env::current_exe()) {
            cleanup_stale_backup(&exe, target);
        }
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}
