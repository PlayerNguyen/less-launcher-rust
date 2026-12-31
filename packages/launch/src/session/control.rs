use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread;

use less_core::{Instance, LogLevel};

use crate::model::{LaunchPhase, LaunchRequest, LaunchUpdate, STEP_DELAY};
use crate::process::{ChildSlot, kill_child};

use super::launch::run_worker;
use super::LaunchSession;

impl LaunchSession {
    /// Legacy timed simulation used by scene snapshots and existing tests.
    ///
    /// For the real manifest-driven launch use [`LaunchSession::begin_request`].
    ///
    /// # Arguments
    ///
    /// * `now` - Current clock time in seconds used to schedule the next simulated step.
    /// * `inst` - Instance metadata used to build the simulated launch steps.
    ///
    /// # Returns
    ///
    /// The first simulated [`LaunchUpdate`], or `None` when the session is not idle.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let update = session.begin(0.0, &instance);
    /// ```
    pub fn begin(&mut self, now: f64, inst: &Instance) -> Option<LaunchUpdate> {
        if self.phase != LaunchPhase::Idle {
            return None;
        }
        self.simulated = true;
        self.rx = None;
        self.cancel = None;
        self.child = None;
        self.progress = None;
        self.steps = Self::build_steps(inst);
        self.instance_name.clone_from(&inst.name);
        self.next_step = 0;
        let first = self.fire_next();
        self.next_at = now + STEP_DELAY;
        first
    }

    /// Starts the real manifest-driven launch on a worker thread.
    ///
    /// Returns immediately with a `Preparing` update. Progress and logs arrive through
    /// [`LaunchSession::poll`].
    ///
    /// # Arguments
    ///
    /// * `_now` - Unused clock time kept for signature compatibility with the simulated flow.
    /// * `request` - Launch request describing the instance and launch options.
    ///
    /// # Returns
    ///
    /// The initial `Preparing` log [`LaunchUpdate`], or `None` when a launch is already active.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let update = session.begin_request(0.0, request);
    /// ```
    pub fn begin_request(&mut self, _now: f64, request: LaunchRequest) -> Option<LaunchUpdate> {
        if self.phase != LaunchPhase::Idle || self.rx.is_some() {
            return None;
        }
        self.simulated = false;
        self.steps.clear();
        self.next_step = 0;
        self.next_at = 0.0;
        self.progress = None;
        self.instance_name = request.instance.name.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let child: ChildSlot = Arc::new(Mutex::new(None));
        let (tx, rx) = channel();

        let worker_cancel = cancel.clone();
        let worker_child = child.clone();
        let worker_tx = tx.clone();
        let version = request.instance.version.clone();
        let loader = request.instance.loader;
        let name = request.instance.name.clone();
        thread::spawn(move || {
            run_worker(request, worker_tx, worker_cancel, worker_child);
        });

        self.cancel = Some(cancel);
        self.child = Some(child);
        self.rx = Some(rx);
        self.phase = LaunchPhase::Preparing;
        Some(LaunchUpdate::log(
            LaunchPhase::Preparing,
            LogLevel::Info,
            format!("[Launcher] Preparing launch for {name} (Minecraft {version}, {loader})..."),
        ))
    }

    /// Stops a running session, or cancels a launch still in progress, without blocking.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A finished [`LaunchUpdate`] reporting the reset to idle, or `None` when already idle.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let update = session.stop();
    /// ```
    pub fn stop(&mut self) -> Option<LaunchUpdate> {
        if self.phase == LaunchPhase::Idle {
            return None;
        }
        let was_launching = self.phase.is_busy();
        let message = if was_launching {
            format!("[Launcher] Launch cancelled for {}.", self.instance_name)
        } else {
            "[Process] User requested closing the Minecraft client (code 0).".to_string()
        };
        if !self.simulated {
            if let Some(cancel) = &self.cancel {
                cancel.store(true, Ordering::SeqCst);
            }
            if let Some(child) = &self.child {
                kill_child(child);
            }
            self.rx = None;
            self.cancel = None;
            self.child = None;
        }
        self.phase = LaunchPhase::Idle;
        self.steps.clear();
        self.next_step = 0;
        self.next_at = 0.0;
        self.progress = None;
        Some(LaunchUpdate::finished(
            LaunchPhase::Idle,
            LogLevel::Warn,
            message,
        ))
    }
}
