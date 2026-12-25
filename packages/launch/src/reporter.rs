//! Worker-side progress reporter that sends throttled updates to the session channel.

use std::sync::mpsc::Sender;
use std::time::Instant;

use less_core::LogLevel;

use crate::model::{LaunchPhase, LaunchStage, LaunchUpdate, ProgressSnapshot};
use crate::progress::{ByteCounters, ProgressTracker};

/// Sends log and throttled progress updates from a launch worker.
pub struct Reporter {
    tx: Sender<LaunchUpdate>,
    counters: std::sync::Arc<ByteCounters>,
    tracker: ProgressTracker,
    start: Instant,
    phase: LaunchPhase,
    stage: LaunchStage,
}

impl Reporter {
    pub fn new(tx: Sender<LaunchUpdate>, phase: LaunchPhase, stage: LaunchStage) -> Self {
        let counters = ByteCounters::new();
        let tracker = ProgressTracker::new(counters.clone());
        Reporter {
            tx,
            counters,
            tracker,
            start: Instant::now(),
            phase,
            stage,
        }
    }

    pub fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    pub fn sender(&self) -> Sender<LaunchUpdate> {
        self.tx.clone()
    }

    pub fn counters(&self) -> &std::sync::Arc<ByteCounters> {
        &self.counters
    }

    pub fn add_total(&self, bytes: u64) {
        self.counters.add_total(bytes);
    }

    pub fn set_total(&self, bytes: u64) {
        self.counters.set_total(bytes);
    }

    pub fn phase(&self) -> LaunchPhase {
        self.phase
    }

    pub fn stage(&self) -> LaunchStage {
        self.stage
    }

    pub fn set_phase(&mut self, phase: LaunchPhase) {
        self.phase = phase;
    }

    /// Changes the fine-grained stage and emits throttled progress (or a forced update).
    pub fn set_stage(&mut self, stage: LaunchStage, force_emit: bool) {
        let changed = self.stage != stage;
        self.stage = stage;
        if force_emit {
            self.emit(true);
        } else if changed {
            self.emit(false);
        }
    }

    pub fn snapshot(&mut self) -> ProgressSnapshot {
        let now = self.now();
        self.tracker.snapshot(now, self.stage)
    }

    /// Records a network chunk and emits a throttled progress update.
    pub fn record_network_chunk(&mut self, bytes: u64) {
        let now = self.now();
        self.tracker.record_network_chunk(now, bytes);
        if self.tracker.should_emit(now, false) {
            let snapshot = self.tracker.snapshot(now, self.stage);
            let _ = self.tx.send(LaunchUpdate::progress(self.phase, snapshot));
        }
    }

    /// Records a cached file's bytes (completed progress, no network speed).
    pub fn record_cache_hit(&self, bytes: u64) {
        self.tracker.record_cache_hit(bytes);
    }

    /// Sends a progress update if the throttle allows it or `force` is set.
    pub fn emit(&mut self, force: bool) {
        let now = self.now();
        if self.tracker.should_emit(now, force) {
            let snapshot = self.tracker.snapshot(now, self.stage);
            let _ = self.tx.send(LaunchUpdate::progress(self.phase, snapshot));
        }
    }

    /// Sends a small helper log line.
    pub fn log(&self, level: LogLevel, message: impl Into<String>) {
        let _ = self
            .tx
            .send(LaunchUpdate::log(self.phase, level, message));
    }

    /// Sends the one-time "game started" event for the current phase.
    pub fn started(&self, message: impl Into<String>) {
        let _ = self
            .tx
            .send(LaunchUpdate::started(self.phase, message));
    }

    /// Sends a raw update.
    pub fn send(&self, update: LaunchUpdate) {
        let _ = self.tx.send(update);
    }
}
