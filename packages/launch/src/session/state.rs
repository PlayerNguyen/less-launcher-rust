use less_core::{Instance, Loader, LogLevel};

use crate::model::{LaunchPhase, LaunchUpdate, LaunchUpdateKind, ProgressSnapshot};

use super::{LaunchSession, Step};

impl LaunchSession {
    /// Creates a new idle launch session.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A fresh [`LaunchSession`] initialized with [`Default::default`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let session = LaunchSession::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the current launch phase.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The current [`LaunchPhase`] of the session.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let phase = session.phase();
    /// ```
    pub const fn phase(&self) -> LaunchPhase {
        self.phase
    }

    /// Overall progress percentage.
    ///
    /// Real launches use downloaded byte progress while busy (capped at 99%) and return 100 once
    /// running; the legacy simulation returns the phase milestones.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Progress percentage from `0` to `100`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let percent = session.progress();
    /// ```
    pub fn progress(&self) -> u8 {
        if self.simulated {
            return self.phase.progress();
        }
        if self.phase == LaunchPhase::Running {
            return 100;
        }
        if let Some(snapshot) = &self.progress
            && snapshot.total_bytes > 0
        {
            let percent = (snapshot.ratio() * 100.0).round() as u8;
            return if self.phase.is_busy() {
                percent.min(99)
            } else {
                percent
            };
        }
        self.phase.progress()
    }

    /// Returns the latest progress snapshot reported by the worker.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The most recent [`ProgressSnapshot`], or `None` when no bytes have been reported.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let snapshot = session.progress_snapshot();
    /// ```
    pub fn progress_snapshot(&self) -> Option<&ProgressSnapshot> {
        self.progress.as_ref()
    }

    /// Clock time of the next scheduled legacy step, if one is pending.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The next scheduled time in seconds for simulated busy sessions, otherwise `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let due = session.next_due();
    /// ```
    pub fn next_due(&self) -> Option<f64> {
        if self.simulated {
            self.phase.is_busy().then_some(self.next_at)
        } else {
            None
        }
    }

    /// True while a real worker still holds a channel or the session is not idle.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `true` when a simulated session is not idle or a real session is busy or still connected.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let active = session.is_active();
    /// ```
    pub fn is_active(&self) -> bool {
        if self.simulated {
            self.phase != LaunchPhase::Idle
        } else {
            self.phase != LaunchPhase::Idle || self.rx.is_some()
        }
    }

    /// Returns the name of the instance associated with this session.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The instance name string, or an empty string when no launch has started.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let name = session.instance_name();
    /// ```
    pub fn instance_name(&self) -> &str {
        &self.instance_name
    }

    /// Builds the simulated launch steps for an instance.
    ///
    /// # Arguments
    ///
    /// * `inst` - Instance metadata used to render the simulated log messages.
    ///
    /// # Returns
    ///
    /// A vector of simulated [`Step`] values covering preparing through running.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let steps = LaunchSession::build_steps(&instance);
    /// ```
    pub(super) fn build_steps(inst: &Instance) -> Vec<Step> {
        let auth = if inst.loader == Loader::Vanilla {
            String::new()
        } else {
            format!(" (loader {})", inst.loader)
        };
        vec![
            Step {
                phase: LaunchPhase::Preparing,
                level: LogLevel::Info,
                message: format!(
                    "[Launcher] Verifying configuration files for {} ({}{})...",
                    inst.name, inst.version, auth
                ),
            },
            Step {
                phase: LaunchPhase::Resources,
                level: LogLevel::Info,
                message: "[Assets] Checking 3,412 sound and texture objects...".into(),
            },
            Step {
                phase: LaunchPhase::StartingJvm,
                level: LogLevel::Info,
                message: format!(
                    "[JVM] Allocating -Xmx{}G -XX:+UseG1GC with JDK 21...",
                    inst.ram_gb
                ),
            },
            Step {
                phase: LaunchPhase::Running,
                level: LogLevel::Info,
                message: format!(
                    "[Client] Minecraft {} ({}) launched successfully!",
                    inst.version, inst.loader
                ),
            },
        ]
    }

    /// Emits the next simulated step and advances the session phase.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The emitted [`LaunchUpdate`], or `None` when no simulated steps remain.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let update = session.fire_next();
    /// ```
    pub(super) fn fire_next(&mut self) -> Option<LaunchUpdate> {
        let step = self.steps.get(self.next_step)?.clone();
        self.next_step += 1;
        self.phase = step.phase;
        let mut update = LaunchUpdate::log(step.phase, step.level, step.message);
        if step.phase == LaunchPhase::Running {
            update.kind = LaunchUpdateKind::Started;
        }
        Some(update)
    }
}
