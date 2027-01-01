//! Per-instance playtime tracking while a game session is running.

use less_date::now_unix;

use crate::state::LessState;

/// Seconds between periodic profile saves while the game keeps running.
const PERSIST_INTERVAL_SECS: f64 = 30.0;

impl LessState {
    /// Resolves the instance id that the current launch belongs to.
    /// # Arguments
    /// No arguments.
    /// # Returns
    /// The tracked launch instance id, falling back to the selected instance, or `None` when
    /// that instance no longer exists in the active profile.
    /// # Examples
    /// ```rust,ignore
    /// let id = state.launched_instance_id();
    /// ```
    fn launched_instance_id(&self) -> Option<String> {
        self.launch_instance_id
            .clone()
            .or_else(|| self.selected_instance().map(|inst| inst.id.clone()))
            .filter(|id| self.instances.iter().any(|inst| &inst.id == id))
    }

    /// Starts playtime tracking and records the last-played timestamp.
    /// # Arguments
    /// No arguments.
    /// # Returns
    /// Nothing is returned; the launched instance receives the current UTC timestamp as
    /// `last_played` and playtime sampling begins.
    /// # Examples
    /// ```rust,ignore
    /// state.begin_playtime();
    /// ```
    pub(crate) fn begin_playtime(&mut self) {
        let Some(id) = self.launched_instance_id() else {
            return;
        };
        let timestamp = less_date::format_unix(now_unix());
        let Some(inst) = self.instances.iter_mut().find(|inst| inst.id == id) else {
            return;
        };
        inst.last_played = timestamp;
        self.play_start_hours = f64::from(inst.playtime_hours);
        self.play_elapsed_secs = 0.0;
        self.play_unsaved_secs = 0.0;
        self.play_last_tick = self.clock;
        self.playing_instance = Some(id);
        self.sync_active_instances();
    }

    /// Adds elapsed clock time to the tracked instance playtime.
    /// # Arguments
    /// * `now` - Current launcher clock time in seconds.
    /// # Returns
    /// `true` when the displayed one-decimal playtime label changed, otherwise `false`.
    /// # Examples
    /// ```rust,ignore
    /// let changed = state.accumulate_playtime(12.5);
    /// ```
    fn accumulate_playtime(&mut self, now: f64) -> bool {
        let Some(id) = self.playing_instance.clone() else {
            return false;
        };
        let delta = (now - self.play_last_tick).max(0.0);
        if delta <= 0.0 {
            return false;
        }
        self.play_last_tick = now;
        self.play_elapsed_secs += delta;
        self.play_unsaved_secs += delta;
        let hours = self.play_start_hours + self.play_elapsed_secs / 3600.0;
        let Some(inst) = self.instances.iter_mut().find(|inst| inst.id == id) else {
            self.playing_instance = None;
            self.launch_instance_id = None;
            return false;
        };
        let before = inst.playtime_hours;
        inst.playtime_hours = hours as f32;
        (before * 10.0).floor() != (inst.playtime_hours * 10.0).floor()
    }

    /// Samples running-session playtime once per frame and flushes when the launch stops.
    /// # Arguments
    /// * `now` - Current launcher clock time in seconds.
    /// # Returns
    /// `true` when the visible playtime label changed, otherwise `false`.
    /// # Examples
    /// ```rust,ignore
    /// let changed = state.tick_playtime(12.5);
    /// ```
    pub(crate) fn tick_playtime(&mut self, now: f64) -> bool {
        if self.playing_instance.is_none() {
            return false;
        }
        let changed = self.accumulate_playtime(now);
        if !self.launch.phase().is_running() {
            self.finish_playtime();
            return changed;
        }
        if self.play_unsaved_secs >= PERSIST_INTERVAL_SECS {
            self.play_unsaved_secs = 0.0;
            self.persist_profiles();
        }
        changed
    }

    /// Flushes the final playtime delta, clears tracking and persists profiles.
    /// # Arguments
    /// No arguments.
    /// # Returns
    /// Nothing is returned; accumulated playtime is written to the instance and saved.
    /// # Examples
    /// ```rust,ignore
    /// state.finish_playtime();
    /// ```
    pub(crate) fn finish_playtime(&mut self) {
        if self.playing_instance.is_none() {
            return;
        }
        self.accumulate_playtime(self.clock);
        self.playing_instance = None;
        self.play_elapsed_secs = 0.0;
        self.play_unsaved_secs = 0.0;
        self.launch_instance_id = None;
        self.sync_active_instances();
        self.persist_profiles();
    }
}
