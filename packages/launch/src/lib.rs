//! Timed launch flow for Less Launcher, kept as a pure state machine.
//!
//! The UI feeds the current clock into [`LaunchSession::begin`], [`LaunchSession::poll`]
//! and [`LaunchSession::stop`]. Each call returns zero or more [`LaunchUpdate`]s that
//! the caller turns into log lines, toasts and status labels.

use less_core::{Instance, Loader, LogLevel};

/// Seconds between two launch steps.
pub const STEP_DELAY: f64 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchPhase {
    Idle,
    Preparing,
    Resources,
    StartingJvm,
    Running,
}

impl LaunchPhase {
    pub const fn progress(self) -> u8 {
        match self {
            LaunchPhase::Idle => 0,
            LaunchPhase::Preparing => 25,
            LaunchPhase::Resources => 55,
            LaunchPhase::StartingJvm => 85,
            LaunchPhase::Running => 100,
        }
    }

    pub const fn status_label(self) -> &'static str {
        match self {
            LaunchPhase::Idle => "Sẵn sàng khởi chạy",
            LaunchPhase::Preparing => "Đang chuẩn bị...",
            LaunchPhase::Resources => "Đang tải tài nguyên...",
            LaunchPhase::StartingJvm => "Đang khởi chạy JVM...",
            LaunchPhase::Running => "Đang chạy",
        }
    }

    pub const fn button_label(self) -> &'static str {
        match self {
            LaunchPhase::Idle => "KHỞI CHẠY",
            LaunchPhase::Preparing => "ĐANG CHUẨN BỊ...",
            LaunchPhase::Resources => "ĐANG TẢI...",
            LaunchPhase::StartingJvm => "ĐANG KHỞI CHẠY...",
            LaunchPhase::Running => "DỪNG",
        }
    }

    pub const fn is_busy(self) -> bool {
        matches!(self, LaunchPhase::Preparing | LaunchPhase::Resources | LaunchPhase::StartingJvm)
    }

    pub const fn is_running(self) -> bool {
        matches!(self, LaunchPhase::Running)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchUpdate {
    pub phase: LaunchPhase,
    pub level: LogLevel,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Step {
    phase: LaunchPhase,
    level: LogLevel,
    message: String,
}

#[derive(Clone, Debug)]
pub struct LaunchSession {
    phase: LaunchPhase,
    /// Index of the next step to fire while launching.
    next_step: usize,
    next_at: f64,
    steps: Vec<Step>,
    instance_name: String,
}

impl Default for LaunchSession {
    fn default() -> Self {
        LaunchSession {
            phase: LaunchPhase::Idle,
            next_step: 0,
            next_at: 0.0,
            steps: Vec::new(),
            instance_name: String::new(),
        }
    }
}

impl LaunchSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn phase(&self) -> LaunchPhase {
        self.phase
    }

    pub const fn progress(&self) -> u8 {
        self.phase.progress()
    }

    /// Clock time of the next scheduled step, if one is pending.
    pub fn next_due(&self) -> Option<f64> {
        self.phase.is_busy().then_some(self.next_at)
    }

    pub fn instance_name(&self) -> &str {
        &self.instance_name
    }

    fn build_steps(inst: &Instance) -> Vec<Step> {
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

    /// Starts a launch if idle. The first step fires immediately and later steps are
    /// scheduled relative to `now`.
    pub fn begin(&mut self, now: f64, inst: &Instance) -> Option<LaunchUpdate> {
        if self.phase != LaunchPhase::Idle {
            return None;
        }
        self.steps = Self::build_steps(inst);
        self.instance_name.clone_from(&inst.name);
        self.next_step = 0;
        let first = self.fire_next();
        self.next_at = now + STEP_DELAY;
        first
    }

    fn fire_next(&mut self) -> Option<LaunchUpdate> {
        let step = self.steps.get(self.next_step)?.clone();
        self.next_step += 1;
        self.phase = step.phase;
        Some(LaunchUpdate {
            phase: step.phase,
            level: step.level,
            message: step.message,
        })
    }

    /// Advances the session at clock time `now`, returning every step that became due.
    pub fn poll(&mut self, now: f64) -> Vec<LaunchUpdate> {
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

    /// Stops a running session, or cancels a launch that is still in progress.
    pub fn stop(&mut self) -> Option<LaunchUpdate> {
        if self.phase == LaunchPhase::Idle {
            return None;
        }
        let was_launching = self.phase.is_busy();
        self.phase = LaunchPhase::Idle;
        self.steps.clear();
        self.next_step = 0;
        self.next_at = 0.0;
        let (level, message) = if was_launching {
            (
                LogLevel::Warn,
                format!("[Launcher] Launch cancelled for {}.", self.instance_name),
            )
        } else {
            (
                LogLevel::Warn,
                "[Process] User requested closing the Minecraft client (code 0).".into(),
            )
        };
        Some(LaunchUpdate {
            phase: LaunchPhase::Idle,
            level,
            message,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use less_core::seed_instances;

    #[test]
    fn launch_progresses_through_all_four_steps_on_schedule() {
        let inst = seed_instances().remove(0);
        let mut session = LaunchSession::new();
        let first = session.begin(10.0, &inst).expect("first step fires immediately");
        assert_eq!(first.phase, LaunchPhase::Preparing);
        assert_eq!(session.progress(), 25);

        assert!(session.poll(10.5).is_empty());
        assert_eq!(session.phase(), LaunchPhase::Preparing);

        let updates = session.poll(10.9);
        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].phase, LaunchPhase::Resources);

        let updates = session.poll(12.8);
        assert_eq!(updates.len(), 2, "catch up two overdue steps");
        assert_eq!(updates[1].phase, LaunchPhase::Running);
        assert_eq!(session.progress(), 100);
        assert!(session.next_due().is_none());
        assert!(session.poll(20.0).is_empty(), "running launches emit nothing more");
    }

    #[test]
    fn stop_returns_to_idle_and_reports_the_instance() {
        let inst = seed_instances().remove(0);
        let mut session = LaunchSession::new();
        session.begin(0.0, &inst);
        assert!(session.stop().is_some());
        assert_eq!(session.phase(), LaunchPhase::Idle);
        assert!(session.stop().is_none());
    }

    #[test]
    fn cannot_begin_while_launching() {
        let inst = seed_instances().remove(0);
        let mut session = LaunchSession::new();
        assert!(session.begin(0.0, &inst).is_some());
        assert!(session.begin(0.1, &inst).is_none());
    }
}
