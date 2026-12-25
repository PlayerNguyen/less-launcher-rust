//! Spawning the Minecraft JVM without a shell and streaming stdout/stderr to the Console view.

mod spawn;
mod wait;

use std::process::{Child, ExitStatus};
use std::sync::{Arc, Mutex};
use std::thread;

pub use spawn::spawn_game;

/// Process exit summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessExit {
    pub code: Option<i32>,
    pub success: bool,
}

impl ProcessExit {
    pub fn from_status(status: ExitStatus) -> Self {
        ProcessExit {
            code: status.code(),
            success: status.success(),
        }
    }

    pub fn describe(&self) -> String {
        match (self.code, self.success) {
            (Some(code), true) => format!("exited normally with code {code}"),
            (Some(code), false) => format!("exited with code {code}"),
            (None, true) => "exited normally".to_string(),
            (None, false) => "terminated without an exit code".to_string(),
        }
    }
}

/// Handle to a spawned game process and its output reader threads.
pub struct RunningProcess {
    pub(super) child_slot: Arc<Mutex<Option<Child>>>,
    pub(super) readers: Vec<thread::JoinHandle<()>>,
}

/// Shared slot used to kill the child process from [`crate::LaunchSession::stop`].
pub type ChildSlot = Arc<Mutex<Option<Child>>>;

/// Kills any child currently stored in `slot`. Never blocks on process waiting.
pub fn kill_child(slot: &ChildSlot) {
    if let Ok(mut guard) = slot.lock()
        && let Some(child) = guard.as_mut()
    {
        let _ = child.kill();
    }
}

#[cfg(test)]
#[path = "test_process.rs"]
mod tests;
