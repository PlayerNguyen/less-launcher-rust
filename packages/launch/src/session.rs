//! Non-blocking launch session and background worker orchestration.
//!
//! [`LaunchSession::begin_request`] spawns a worker thread and returns immediately. All HTTP,
//! hashing, file I/O, extraction, runtime installation and process handling happen on that worker.
//! [`LaunchSession::poll`] only drains worker events with `try_recv()`, and [`LaunchSession::stop`]
//! sets cancellation flags / kills the child promptly.

mod control;
mod launch;
mod poll;
mod resources;
mod start;
mod state;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Receiver;

use less_core::LogLevel;

use crate::model::{LaunchPhase, LaunchUpdate, ProgressSnapshot};
use crate::process::ChildSlot;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Step {
    pub(super) phase: LaunchPhase,
    pub(super) level: LogLevel,
    pub(super) message: String,
}

/// Launch state machine and real background worker handle.
#[derive(Debug)]
pub struct LaunchSession {
    pub(super) phase: LaunchPhase,
    /// Legacy simulated flow fields (kept for scenes/tests compatibility).
    pub(super) next_step: usize,
    pub(super) next_at: f64,
    pub(super) steps: Vec<Step>,
    pub(super) simulated: bool,
    pub(super) instance_name: String,
    /// Real worker event receiver, if a launch is active.
    pub(super) rx: Option<Receiver<LaunchUpdate>>,
    pub(super) cancel: Option<Arc<AtomicBool>>,
    pub(super) child: Option<ChildSlot>,
    pub(super) progress: Option<ProgressSnapshot>,
}

impl Default for LaunchSession {
    /// Creates an idle session configured for the legacy simulated flow.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`LaunchSession`] in [`LaunchPhase::Idle`] with empty steps and no active worker.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let session = LaunchSession::default();
    /// assert_eq!(session.phase(), LaunchPhase::Idle);
    /// ```
    fn default() -> Self {
        LaunchSession {
            phase: LaunchPhase::Idle,
            next_step: 0,
            next_at: 0.0,
            steps: Vec::new(),
            simulated: true,
            instance_name: String::new(),
            rx: None,
            cancel: None,
            child: None,
            progress: None,
        }
    }
}

#[cfg(test)]
#[path = "test_session.rs"]
mod tests;
