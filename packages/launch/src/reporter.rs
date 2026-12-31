//! Worker-side progress reporter that sends throttled updates to the session channel.

use std::sync::mpsc::Sender;
use std::time::Instant;

use less_core::LogLevel;
use less_logging::{Log, LogFactory};

use crate::model::{LaunchPhase, LaunchStage, LaunchUpdate, ProgressSnapshot};
use crate::progress::{ByteCounters, ProgressTracker};

mod events;

/// Sends log and throttled progress updates from a launch worker.
pub struct Reporter {
    pub(super) tx: Sender<LaunchUpdate>,
    counters: std::sync::Arc<ByteCounters>,
    tracker: ProgressTracker,
    start: Instant,
    pub(super) phase: LaunchPhase,
    stage: LaunchStage,
    log_factory: Option<LogFactory>,
    log: Option<Log>,
}

impl Reporter {
    /// Creates a reporter for the given channel, phase and stage.
    ///
    /// # Arguments
    ///
    /// * `tx` - Channel used to send updates to the session.
    /// * `phase` - Initial high-level launch phase.
    /// * `stage` - Initial fine-grained launch stage.
    ///
    /// # Returns
    ///
    /// A new `Reporter` with zeroed counters and an active start clock.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let reporter = Reporter::new(tx, LaunchPhase::Preparing, LaunchStage::Preparing);
    /// ```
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
            log_factory: None,
            log: None,
        }
    }

    /// Attaches the persistent `<root>/logs/client.log` factory.
    ///
    /// # Arguments
    ///
    /// * `log_factory` - Optional log factory used to create the client log handle.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the reporter stores the factory and creates its client log handle.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.set_log_factory(Some(factory));
    /// ```
    pub fn set_log_factory(&mut self, log_factory: Option<LogFactory>) {
        self.log = log_factory.as_ref().map(|factory| factory.create(""));
        self.log_factory = log_factory;
    }

    /// Creates a `[Game]` log handle from the attached factory, if any.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `Some(log)` when a log factory is attached, otherwise `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let game_log = reporter.game_log();
    /// ```
    pub fn game_log(&self) -> Option<Log> {
        self.log_factory
            .as_ref()
            .map(|factory| factory.create("[Game]"))
    }

    /// Writes a message to the attached client log handle if present.
    ///
    /// # Arguments
    ///
    /// * `level` - Log severity for the entry.
    /// * `message` - Raw message text to write.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the message is persisted when a log handle is attached.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.write_log(LogLevel::Info, "preparing");
    /// ```
    pub(super) fn write_log(&self, level: LogLevel, message: &str) {
        if let Some(log) = &self.log {
            log.raw(level, message);
        }
    }

    /// Returns elapsed time since the reporter was created in seconds.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Seconds elapsed since construction as a float.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let now = reporter.now();
    /// ```
    pub fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    /// Returns a clone of the update channel sender.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A cloned `Sender<LaunchUpdate>` for sharing with worker threads.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let sender = reporter.sender();
    /// ```
    pub fn sender(&self) -> Sender<LaunchUpdate> {
        self.tx.clone()
    }

    /// Returns the shared byte counters used by this reporter.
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
    /// let counters = reporter.counters();
    /// ```
    pub fn counters(&self) -> &std::sync::Arc<ByteCounters> {
        &self.counters
    }

    /// Adds bytes to the expected total byte counter.
    ///
    /// # Arguments
    ///
    /// * `bytes` - Number of bytes to add to the total.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the total counter is updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.add_total(1024);
    /// ```
    pub fn add_total(&self, bytes: u64) {
        self.counters.add_total(bytes);
    }

    /// Sets the expected total byte counter.
    ///
    /// # Arguments
    ///
    /// * `bytes` - New total byte value.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the total counter is overwritten.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.set_total(total);
    /// ```
    pub fn set_total(&self, bytes: u64) {
        self.counters.set_total(bytes);
    }

    /// Returns the current high-level launch phase.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The phase stored on the reporter.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let phase = reporter.phase();
    /// ```
    pub fn phase(&self) -> LaunchPhase {
        self.phase
    }

    /// Returns the current fine-grained launch stage.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The stage stored on the reporter.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let stage = reporter.stage();
    /// ```
    pub fn stage(&self) -> LaunchStage {
        self.stage
    }

    /// Sets the high-level launch phase without emitting an update.
    ///
    /// # Arguments
    ///
    /// * `phase` - New launch phase to store.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the reporter phase is updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.set_phase(LaunchPhase::Running);
    /// ```
    pub fn set_phase(&mut self, phase: LaunchPhase) {
        self.phase = phase;
    }

    /// Changes the fine-grained stage and emits throttled progress (or a forced update).
    ///
    /// # Arguments
    ///
    /// * `stage` - New stage to store and report.
    /// * `force_emit` - When `true`, emit immediately regardless of the throttle.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the stage is updated and an update may be sent.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.set_stage(LaunchStage::Downloading, true);
    /// ```
    pub fn set_stage(&mut self, stage: LaunchStage, force_emit: bool) {
        let changed = self.stage != stage;
        self.stage = stage;
        if force_emit {
            self.emit(true);
        } else if changed {
            self.emit(false);
        }
    }

    /// Builds a progress snapshot for the current stage at the current time.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A `ProgressSnapshot` reflecting current counters, speed and ETA.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let snapshot = reporter.snapshot();
    /// ```
    pub fn snapshot(&mut self) -> ProgressSnapshot {
        let now = self.now();
        self.tracker.snapshot(now, self.stage)
    }

    /// Records a network chunk and emits a throttled progress update.
    ///
    /// # Arguments
    ///
    /// * `bytes` - Number of network bytes received.
    ///
    /// # Returns
    ///
    /// Nothing is returned; counters are updated and an update may be sent.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.record_network_chunk(8192);
    /// ```
    pub fn record_network_chunk(&mut self, bytes: u64) {
        let now = self.now();
        self.tracker.record_network_chunk(now, bytes);
        if self.tracker.should_emit(now, false) {
            let snapshot = self.tracker.snapshot(now, self.stage);
            let _ = self.tx.send(LaunchUpdate::progress(self.phase, snapshot));
        }
    }

    /// Records a cached file's bytes (completed progress, no network speed).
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
    /// reporter.record_cache_hit(4096);
    /// ```
    pub fn record_cache_hit(&self, bytes: u64) {
        self.tracker.record_cache_hit(bytes);
    }

    /// Sends a progress update if the throttle allows it or `force` is set.
    ///
    /// # Arguments
    ///
    /// * `force` - When `true`, bypass the throttle interval.
    ///
    /// # Returns
    ///
    /// Nothing is returned; an update may be sent on the channel.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.emit(true);
    /// ```
    pub fn emit(&mut self, force: bool) {
        let now = self.now();
        if self.tracker.should_emit(now, force) {
            let snapshot = self.tracker.snapshot(now, self.stage);
            let _ = self.tx.send(LaunchUpdate::progress(self.phase, snapshot));
        }
    }
}
