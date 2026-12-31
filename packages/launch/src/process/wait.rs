use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use less_error::{Error, Result};

use super::{ProcessExit, RunningProcess};

impl RunningProcess {
    /// Waits for the process to exit while checking cancellation every 20 ms.
    ///
    /// `stop()` kills the child through the shared [`crate::process::ChildSlot`] so this loop
    /// wakes promptly.
    ///
    /// # Arguments
    ///
    /// * `cancel` - Shared cancellation flag set when the user stops the launch.
    ///
    /// # Returns
    ///
    /// `Ok(Some(exit))` for a normal exit, `Ok(None)` when cancelled or the child was already
    /// taken, or an error if polling the child fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let exit = process.wait(cancel.clone())?;
    /// ```
    pub fn wait(self, cancel: Arc<AtomicBool>) -> Result<Option<ProcessExit>> {
        let status = loop {
            {
                let mut guard = self
                    .child_slot
                    .lock()
                    .map_err(|_| Error::Other("process slot poisoned".into()))?;
                if let Some(child) = guard.as_mut() {
                    match child.try_wait() {
                        Ok(Some(status)) => {
                            guard.take();
                            break Some(status);
                        }
                        Ok(None) => {}
                        Err(err) => return Err(err.into()),
                    }
                } else {
                    break None;
                }
            }
            if cancel.load(Ordering::SeqCst) {
                if let Ok(mut guard) = self.child_slot.lock()
                    && let Some(child) = guard.as_mut()
                {
                    let _ = child.kill();
                }
            }
            thread::sleep(Duration::from_millis(20));
        };
        for reader in self.readers {
            let _ = reader.join();
        }
        if cancel.load(Ordering::SeqCst) {
            return Ok(None);
        }
        Ok(status.map(ProcessExit::from_status))
    }
}
