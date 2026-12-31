use less_core::LogLevel;

use crate::model::{LaunchPhase, ProgressSnapshot};

/// How a [`LaunchUpdate`] affects the UI/log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchUpdateKind {
    /// An informational/log line.
    Log,
    /// The game process has just launched (emits the launch-success toast once).
    Started,
    /// A throttled progress sample; does not add a console line.
    Progress,
    /// Launch finished or process exited normally/with a handled code.
    Finished,
    /// Launch failed with a clear error.
    Failed,
}

/// Update sent from the worker thread and drained by [`crate::LaunchSession::poll`].
#[derive(Clone, Debug, PartialEq)]
pub struct LaunchUpdate {
    pub phase: LaunchPhase,
    pub level: LogLevel,
    pub message: String,
    pub kind: LaunchUpdateKind,
    pub progress: Option<ProgressSnapshot>,
}

impl LaunchUpdate {
    /// Creates a log update for the given phase and level.
    ///
    /// # Arguments
    ///
    /// * `phase` - Launch phase associated with the message.
    /// * `level` - Log severity for the message.
    /// * `message` - Message text, any string-like value.
    ///
    /// # Returns
    ///
    /// A `LaunchUpdate` with kind `Log` and no progress snapshot.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let update = LaunchUpdate::log(LaunchPhase::Resources, LogLevel::Info, "loading");
    /// ```
    pub fn log(phase: LaunchPhase, level: LogLevel, message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase,
            level,
            message: message.into(),
            kind: LaunchUpdateKind::Log,
            progress: None,
        }
    }

    /// The one-time event emitted when the Java process was spawned successfully.
    ///
    /// # Arguments
    ///
    /// * `phase` - Launch phase at the time the process started.
    /// * `message` - Message text, any string-like value.
    ///
    /// # Returns
    ///
    /// A `LaunchUpdate` with kind `Started` at info level.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let update = LaunchUpdate::started(LaunchPhase::Running, "Game started");
    /// ```
    pub fn started(phase: LaunchPhase, message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase,
            level: LogLevel::Info,
            message: message.into(),
            kind: LaunchUpdateKind::Started,
            progress: None,
        }
    }

    /// Creates a progress update carrying a fresh snapshot.
    ///
    /// # Arguments
    ///
    /// * `phase` - Launch phase associated with the snapshot.
    /// * `progress` - Progress snapshot to send.
    ///
    /// # Returns
    ///
    /// A `LaunchUpdate` with kind `Progress`, info level and an empty message.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let update = LaunchUpdate::progress(LaunchPhase::Resources, snapshot);
    /// ```
    pub fn progress(phase: LaunchPhase, progress: ProgressSnapshot) -> Self {
        LaunchUpdate {
            phase,
            level: LogLevel::Info,
            message: String::new(),
            kind: LaunchUpdateKind::Progress,
            progress: Some(progress),
        }
    }

    /// Creates a terminal finished update for the given phase and level.
    ///
    /// # Arguments
    ///
    /// * `phase` - Launch phase to report.
    /// * `level` - Log severity for the message.
    /// * `message` - Message text, any string-like value.
    ///
    /// # Returns
    ///
    /// A `LaunchUpdate` with kind `Finished` and no progress snapshot.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let update = LaunchUpdate::finished(LaunchPhase::Idle, LogLevel::Info, "done");
    /// ```
    pub fn finished(phase: LaunchPhase, level: LogLevel, message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase,
            level,
            message: message.into(),
            kind: LaunchUpdateKind::Finished,
            progress: None,
        }
    }

    /// Creates a terminal failure update in the idle phase at error level.
    ///
    /// # Arguments
    ///
    /// * `message` - Error message text, any string-like value.
    ///
    /// # Returns
    ///
    /// A `LaunchUpdate` with kind `Failed` and no progress snapshot.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let update = LaunchUpdate::failed("launch failed");
    /// ```
    pub fn failed(message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase: LaunchPhase::Idle,
            level: LogLevel::Error,
            message: message.into(),
            kind: LaunchUpdateKind::Failed,
            progress: None,
        }
    }

    /// Reports whether this update is a throttled progress sample.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `true` when the update kind is `Progress`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// assert!(update.is_progress());
    /// ```
    pub fn is_progress(&self) -> bool {
        self.kind == LaunchUpdateKind::Progress
    }
}
