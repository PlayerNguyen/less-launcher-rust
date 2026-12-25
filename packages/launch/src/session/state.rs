use less_core::{Instance, Loader, LogLevel};

use crate::model::{LaunchPhase, LaunchUpdate, LaunchUpdateKind, ProgressSnapshot};

use super::{LaunchSession, Step};

impl LaunchSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn phase(&self) -> LaunchPhase {
        self.phase
    }

    /// Overall progress percentage.
    ///
    /// Real launches use downloaded byte progress while busy (capped at 99%) and return 100 once
    /// running; the legacy simulation returns the phase milestones.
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

    pub fn progress_snapshot(&self) -> Option<&ProgressSnapshot> {
        self.progress.as_ref()
    }

    /// Clock time of the next scheduled legacy step, if one is pending.
    pub fn next_due(&self) -> Option<f64> {
        if self.simulated {
            self.phase.is_busy().then_some(self.next_at)
        } else {
            None
        }
    }

    /// True while a real worker still holds a channel or the session is not idle.
    pub fn is_active(&self) -> bool {
        if self.simulated {
            self.phase != LaunchPhase::Idle
        } else {
            self.phase != LaunchPhase::Idle || self.rx.is_some()
        }
    }

    pub fn instance_name(&self) -> &str {
        &self.instance_name
    }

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
