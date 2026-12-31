use std::sync::mpsc::TryRecvError;

use crate::model::{LaunchPhase, LaunchUpdate, LaunchUpdateKind, STEP_DELAY};

use super::LaunchSession;

impl LaunchSession {
    /// Advances the session and returns every update currently available.
    ///
    /// In real mode this only calls `try_recv()` and never blocks; `now` is used by the legacy
    /// simulated flow.
    ///
    /// # Arguments
    ///
    /// * `now` - Current clock time in seconds, used only by the simulated flow.
    ///
    /// # Returns
    ///
    /// All [`LaunchUpdate`] events drained during this poll, in order.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let updates = session.poll(1.5);
    /// ```
    pub fn poll(&mut self, now: f64) -> Vec<LaunchUpdate> {
        if self.simulated {
            return self.poll_simulated(now);
        }
        let mut updates = Vec::new();
        let mut disconnected = false;
        {
            let mut drained = Vec::new();
            if let Some(rx) = &self.rx {
                loop {
                    match rx.try_recv() {
                        Ok(update) => drained.push(update),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            disconnected = true;
                            break;
                        }
                    }
                }
            }
            for update in drained {
                self.apply_event(&update);
                updates.push(update);
            }
        }
        if disconnected {
            self.rx = None;
            self.cancel = None;
            self.child = None;
            if self.phase != LaunchPhase::Idle {
                self.phase = LaunchPhase::Idle;
                updates.push(LaunchUpdate::failed(
                    "[Launcher] Launch worker stopped unexpectedly.",
                ));
            }
        }
        updates
    }

    /// Fires every simulated step whose scheduled time has been reached.
    ///
    /// # Arguments
    ///
    /// * `now` - Current clock time in seconds compared against scheduled step times.
    ///
    /// # Returns
    ///
    /// The simulated [`LaunchUpdate`] events emitted during this poll.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let updates = session.poll_simulated(2.0);
    /// ```
    fn poll_simulated(&mut self, now: f64) -> Vec<LaunchUpdate> {
        let mut updates = Vec::new();
        if !self.phase.is_busy() {
            return updates;
        }
        while now + 1e-9 >= self.next_at {
            let Some(update) = self.fire_next() else {
                break;
            };
            updates.push(update);
            if !self.phase.is_busy() {
                break;
            }
            self.next_at += STEP_DELAY;
        }
        updates
    }

    /// Applies a worker event to the session state.
    ///
    /// # Arguments
    ///
    /// * `update` - Worker [`LaunchUpdate`] carrying the new phase, optional progress and kind.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the session phase, progress and worker handles are updated in place.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// session.apply_event(&update);
    /// ```
    fn apply_event(&mut self, update: &LaunchUpdate) {
        self.phase = update.phase;
        if let Some(snapshot) = &update.progress {
            self.progress = Some(snapshot.clone());
        }
        if matches!(update.kind, LaunchUpdateKind::Finished | LaunchUpdateKind::Failed) {
            self.rx = None;
            self.cancel = None;
            self.child = None;
        }
    }
}
