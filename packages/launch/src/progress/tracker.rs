use std::collections::HashSet;
use std::sync::Arc;

use crate::model::{LaunchStage, ProgressSnapshot};

use super::ByteCounters;
use super::EventThrottle;
use super::SpeedWindow;

/// Builds progress snapshots from atomic counters, clock and sliding-window speed.
#[derive(Clone)]
pub struct ProgressTracker {
    counters: Arc<ByteCounters>,
    speed: SpeedWindow,
    throttle: EventThrottle,
}

impl ProgressTracker {
    /// Creates a tracker backed by the shared byte counters.
    ///
    /// # Arguments
    ///
    /// * `counters` - Shared atomic counters updated by download workers.
    ///
    /// # Returns
    ///
    /// A `ProgressTracker` with default speed window and throttle.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let tracker = ProgressTracker::new(counters.clone());
    /// ```
    pub fn new(counters: Arc<ByteCounters>) -> Self {
        ProgressTracker {
            counters,
            speed: SpeedWindow::default(),
            throttle: EventThrottle::default(),
        }
    }

    /// Returns the shared byte counters used by this tracker.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A reference to the `Arc<ByteCounters>`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let counters = tracker.counters();
    /// ```
    pub fn counters(&self) -> &Arc<ByteCounters> {
        &self.counters
    }

    /// Records a network chunk and updates both atomic counters and the sliding window.
    ///
    /// # Arguments
    ///
    /// * `now` - Monotonic timestamp in seconds.
    /// * `bytes` - Number of bytes received over the network.
    ///
    /// # Returns
    ///
    /// Nothing is returned; counters and speed samples are updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// tracker.record_network_chunk(now, 8192);
    /// ```
    pub fn record_network_chunk(&mut self, now: f64, bytes: u64) {
        self.counters.add_network_chunk(bytes);
        self.speed.record(now, bytes);
    }

    /// Records a cached/verified file (counts toward completed bytes only).
    ///
    /// # Arguments
    ///
    /// * `bytes` - Number of cached bytes to count as completed.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the completed counter is updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// tracker.record_cache_hit(4096);
    /// ```
    pub fn record_cache_hit(&self, bytes: u64) {
        self.counters.add_cached_completed(bytes);
    }

    /// Builds a snapshot for `stage` at time `now`.
    ///
    /// # Arguments
    ///
    /// * `now` - Monotonic timestamp in seconds.
    /// * `stage` - Current launch stage used to decide whether speed/ETA apply.
    ///
    /// # Returns
    ///
    /// A `ProgressSnapshot` with byte counts and optional speed and ETA.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let snapshot = tracker.snapshot(now, LaunchStage::Downloading);
    /// ```
    pub fn snapshot(&mut self, now: f64, stage: LaunchStage) -> ProgressSnapshot {
        let completed_bytes = self.counters.completed();
        let total_bytes = self.counters.total();
        let speed = if stage.is_network() {
            self.speed.speed(now).filter(|speed| *speed > 0.0)
        } else {
            None
        };
        let remaining = total_bytes.saturating_sub(completed_bytes);
        let eta_seconds = speed.map(|speed| remaining as f64 / speed);
        ProgressSnapshot {
            stage,
            completed_bytes,
            total_bytes,
            speed_bytes_per_sec: speed,
            eta_seconds,
        }
    }

    /// Returns true when a throttled progress event should be emitted at `now`.
    ///
    /// # Arguments
    ///
    /// * `now` - Monotonic timestamp in seconds.
    /// * `force` - When `true`, bypass the throttle interval.
    ///
    /// # Returns
    ///
    /// `true` if the event should be emitted, otherwise `false`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let emit = tracker.should_emit(now, false);
    /// ```
    pub fn should_emit(&mut self, now: f64, force: bool) -> bool {
        self.throttle.should_emit(now, force)
    }
}

/// Tracks deduplicated hashes (used by asset planning tests/helpers).
///
/// # Arguments
///
/// * `values` - Iterable of string values that may contain duplicates.
///
/// # Returns
///
/// A vector preserving first-seen order with duplicates removed.
///
/// # Examples
///
/// ```rust,ignore
/// let unique = unique_order(["a".to_string(), "b".to_string(), "a".to_string()]);
/// ```
pub fn unique_order<I: IntoIterator<Item = String>>(values: I) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .into_iter()
        .filter(|value| seen.insert(value.clone()))
        .collect()
}

#[cfg(test)]
#[path = "test_tracker.rs"]
mod tests;
