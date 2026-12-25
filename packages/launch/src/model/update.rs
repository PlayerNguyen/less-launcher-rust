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
    pub fn started(phase: LaunchPhase, message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase,
            level: LogLevel::Info,
            message: message.into(),
            kind: LaunchUpdateKind::Started,
            progress: None,
        }
    }

    pub fn progress(phase: LaunchPhase, progress: ProgressSnapshot) -> Self {
        LaunchUpdate {
            phase,
            level: LogLevel::Info,
            message: String::new(),
            kind: LaunchUpdateKind::Progress,
            progress: Some(progress),
        }
    }

    pub fn finished(phase: LaunchPhase, level: LogLevel, message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase,
            level,
            message: message.into(),
            kind: LaunchUpdateKind::Finished,
            progress: None,
        }
    }

    pub fn failed(message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase: LaunchPhase::Idle,
            level: LogLevel::Error,
            message: message.into(),
            kind: LaunchUpdateKind::Failed,
            progress: None,
        }
    }

    pub fn is_progress(&self) -> bool {
        self.kind == LaunchUpdateKind::Progress
    }
}
