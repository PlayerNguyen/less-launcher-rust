//! Download progress counters, sliding-window speed and event throttling.
//!
//! Counters use atomics updated per downloaded chunk. Network speed is computed over a sliding
//! 3 second window, and progress events are throttled to ~8 Hz.

use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::model::LaunchStage;

/// Sliding window used for speed calculation (seconds).
pub const SPEED_WINDOW_SECS: f64 = 3.0;
/// Minimum interval between emitted progress events (~8 Hz).
pub const PROGRESS_EVENT_INTERVAL_SECS: f64 = 0.125;

/// Sliding-window bandwidth estimator based on cumulative network byte counts.
#[derive(Clone, Debug)]
pub struct SpeedWindow {
    window_secs: f64,
    samples: VecDeque<(f64, u64)>,
    cumulative: u64,
}

impl Default for SpeedWindow {
    fn default() -> Self {
        Self::new(SPEED_WINDOW_SECS)
    }
}

impl SpeedWindow {
    pub fn new(window_secs: f64) -> Self {
        SpeedWindow {
            window_secs: window_secs.max(0.1),
            samples: VecDeque::new(),
            cumulative: 0,
        }
    }

    /// Records `delta` network bytes transferred at timestamp `now` (seconds).
    pub fn record(&mut self, now: f64, delta: u64) {
        if delta == 0 {
            return;
        }
        if self.samples.is_empty() {
            // Baseline at the first transfer so speed has an elapsed-time denominator.
            self.samples.push_back((now, 0));
        }
        self.cumulative = self.cumulative.saturating_add(delta);
        self.samples.push_back((now, self.cumulative));
        self.prune(now);
    }

    fn prune(&mut self, now: f64) {
        let cutoff = now - self.window_secs;
        while self.samples.len() >= 2 && self.samples[1].0 <= cutoff {
            self.samples.pop_front();
        }
    }

    /// Bytes per second over the sliding window ending at `now`.
    ///
    /// Returns `None` when no traffic has been recorded or the window has no elapsed time.
    pub fn speed(&mut self, now: f64) -> Option<f64> {
        self.prune(now);
        let (baseline_time, baseline_bytes) = *self.samples.front()?;
        let elapsed = now - baseline_time;
        if elapsed <= 0.0 {
            return None;
        }
        let bytes = self.cumulative.saturating_sub(baseline_bytes);
        Some(bytes as f64 / elapsed)
    }

    pub fn cumulative(&self) -> u64 {
        self.cumulative
    }
}

/// Atomic byte counters shared by download workers and progress snapshots.
#[derive(Debug, Default)]
pub struct ByteCounters {
    total: AtomicU64,
    completed: AtomicU64,
    network: AtomicU64,
}

impl ByteCounters {
    pub fn new() -> Arc<Self> {
        Arc::new(ByteCounters::default())
    }

    pub fn add_total(&self, bytes: u64) {
        self.total.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn set_total(&self, bytes: u64) {
        self.total.store(bytes, Ordering::Relaxed);
    }

    pub fn add_network_chunk(&self, bytes: u64) {
        self.network.fetch_add(bytes, Ordering::Relaxed);
        self.completed.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Records a cache hit: counts as completed bytes, never as network speed.
    pub fn add_cached_completed(&self, bytes: u64) {
        self.completed.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn completed(&self) -> u64 {
        self.completed.load(Ordering::Relaxed)
    }

    pub fn total(&self) -> u64 {
        self.total.load(Ordering::Relaxed)
    }

    pub fn network(&self) -> u64 {
        self.network.load(Ordering::Relaxed)
    }
}

/// Throttles progress events to the configured interval while allowing forced events.
#[derive(Clone, Debug)]
pub struct EventThrottle {
    interval_secs: f64,
    last_emit: Option<f64>,
}

impl Default for EventThrottle {
    fn default() -> Self {
        Self::new(PROGRESS_EVENT_INTERVAL_SECS)
    }
}

impl EventThrottle {
    pub fn new(interval_secs: f64) -> Self {
        EventThrottle {
            interval_secs: interval_secs.max(0.0),
            last_emit: None,
        }
    }

    pub fn should_emit(&mut self, now: f64, force: bool) -> bool {
        if force {
            self.last_emit = Some(now);
            return true;
        }
        match self.last_emit {
            None => {
                self.last_emit = Some(now);
                true
            }
            Some(last) if now - last >= self.interval_secs => {
                self.last_emit = Some(now);
                true
            }
            _ => false,
        }
    }
}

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
    pub fn snapshot(&mut self, now: f64, stage: LaunchStage) -> crate::model::ProgressSnapshot {
        let completed_bytes = self.counters.completed();
        let total_bytes = self.counters.total();
        let speed = if stage.is_network() {
            self.speed.speed(now).filter(|speed| *speed > 0.0)
        } else {
            None
        };
        let remaining = total_bytes.saturating_sub(completed_bytes);
        let eta_seconds = speed.map(|speed| remaining as f64 / speed);
        crate::model::ProgressSnapshot {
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
mod tests {
    use super::*;

    #[test]
    fn speed_uses_sliding_window_not_average_since_start() {
        let mut speed = SpeedWindow::new(2.0);
        // 100 bytes/s for the first second, then 1 byte/s for 10 seconds.
        speed.record(0.0, 100);
        speed.record(1.0, 100);
        for step in 2..=12 {
            speed.record(step as f64, 1);
        }
        // At t=12 only ~the last 2 seconds matter: ~1-2 bytes/s, not 200/12≈16.7.
        let rate = speed.speed(12.0).unwrap();
        assert!(rate <= 2.5, "sliding window speed was {rate}");
        assert!(rate >= 0.9, "sliding window speed was {rate}");
    }

    #[test]
    fn cache_hits_count_completed_bytes_but_not_speed() {
        let counters = ByteCounters::new();
        let mut tracker = ProgressTracker::new(counters.clone());
        tracker.counters().add_total(1000);
        tracker.record_network_chunk(1.0, 100);
        tracker.record_cache_hit(400);
        let snapshot = tracker.snapshot(1.1, LaunchStage::Downloading);
        assert_eq!(snapshot.completed_bytes, 500);
        assert_eq!(snapshot.total_bytes, 1000);
        assert_eq!(counters.network(), 100);
        assert!(snapshot.speed_bytes_per_sec.unwrap() > 0.0);
        assert!(snapshot.eta_seconds.is_some());

        let verifying = tracker.snapshot(2.0, LaunchStage::Verifying);
        assert_eq!(verifying.speed_bytes_per_sec, None);
        assert_eq!(verifying.eta_seconds, None);
    }

    #[test]
    fn progress_events_are_throttled_to_requested_rate() {
        let mut throttle = EventThrottle::new(0.125);
        assert!(throttle.should_emit(0.0, false));
        assert!(!throttle.should_emit(0.05, false));
        assert!(!throttle.should_emit(0.124, false));
        assert!(throttle.should_emit(0.125, false));
        assert!(throttle.should_emit(0.126, true), "forced events always pass");
    }

    #[test]
    fn counters_are_atomic_under_concurrent_updates() {
        let counters = ByteCounters::new();
        let mut handles = Vec::new();
        for _ in 0..4 {
            let counters = counters.clone();
            handles.push(std::thread::spawn(move || {
                for _ in 0..1000 {
                    counters.add_network_chunk(10);
                }
            }));
        }
        for handle in handles {
            handle.join().unwrap();
        }
        assert_eq!(counters.completed(), 40_000);
        assert_eq!(counters.network(), 40_000);
    }
}
