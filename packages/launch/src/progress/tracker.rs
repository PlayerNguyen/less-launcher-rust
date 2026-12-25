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
    pub fn new(counters: Arc<ByteCounters>) -> Self {
        ProgressTracker {
            counters,
            speed: SpeedWindow::default(),
            throttle: EventThrottle::default(),
        }
    }

    pub fn counters(&self) -> &Arc<ByteCounters> {
        &self.counters
    }

    /// Records a network chunk and updates both atomic counters and the sliding window.
    pub fn record_network_chunk(&mut self, now: f64, bytes: u64) {
        self.counters.add_network_chunk(bytes);
        self.speed.record(now, bytes);
    }

    /// Records a cached/verified file (counts toward completed bytes only).
    pub fn record_cache_hit(&self, bytes: u64) {
        self.counters.add_cached_completed(bytes);
    }

    /// Builds a snapshot for `stage` at time `now`.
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
    pub fn should_emit(&mut self, now: f64, force: bool) -> bool {
        self.throttle.should_emit(now, force)
    }
}

/// Tracks deduplicated hashes (used by asset planning tests/helpers).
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
