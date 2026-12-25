//! Spawning the Minecraft JVM without a shell and streaming stdout/stderr to the Console view.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use less_core::LogLevel;
use less_error::{Error, Result};
use less_logging::Log;
use less_minecraft::LaunchCommand;

use crate::error::{context, io_context};
use crate::model::{LaunchPhase, LaunchUpdate};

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
    child_slot: Arc<Mutex<Option<Child>>>,
    readers: Vec<thread::JoinHandle<()>>,
}

/// Shared slot used to kill the child process from [`crate::LaunchSession::stop`].
pub type ChildSlot = Arc<Mutex<Option<Child>>>;

/// Spawns `javacommand` directly (never through a shell) in `game_dir`.
pub fn spawn_game(
    command: &LaunchCommand,
    game_dir: &Path,
    child_slot: ChildSlot,
    tx: Sender<LaunchUpdate>,
    game_log: Option<Log>,
) -> Result<RunningProcess> {
    fs::create_dir_all(game_dir)
        .map_err(|err| io_context("cannot create game directory", game_dir, &err))?;
    let mut child = Command::new(&command.java)
        .args(&command.jvm_args)
        .arg(&command.main_class)
        .args(&command.game_args)
        .current_dir(game_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| {
            let mut message = format!("cannot start Java executable {}", command.java.display());
            if cfg!(all(target_os = "macos", target_arch = "aarch64"))
                && command.java.to_string_lossy().contains("jre-legacy")
            {
                message.push_str(
                    " (Java 8 on macOS is x86_64; install Rosetta 2 with `softwareupdate --install-rosetta`)",
                );
            }
            context(message, err.into())
        })?;

    let mut readers = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        let tx = tx.clone();
        let game_log = game_log.clone();
        readers.push(thread::spawn(move || {
            stream_lines(stdout, tx, LogLevel::Info, game_log)
        }));
    }
    if let Some(stderr) = child.stderr.take() {
        let tx = tx.clone();
        readers.push(thread::spawn(move || {
            stream_lines(stderr, tx, LogLevel::Warn, game_log)
        }));
    }
    {
        let mut guard = child_slot
            .lock()
            .map_err(|_| Error::Other("process slot poisoned".into()))?;
        *guard = Some(child);
    }
    Ok(RunningProcess {
        child_slot,
        readers,
    })
}

fn stream_lines<R: std::io::Read>(
    reader: R,
    tx: Sender<LaunchUpdate>,
    level: LogLevel,
    game_log: Option<Log>,
) {
    let buffered = BufReader::new(reader);
    for line in buffered.lines() {
        match line {
            Ok(line) => {
                let message = match &game_log {
                    Some(log) => {
                        log.log(level, &line);
                        log.format(&line)
                    }
                    None => format!("[Game] {line}"),
                };
                if tx
                    .send(LaunchUpdate::log(
                        LaunchPhase::Running,
                        level,
                        message,
                    ))
                    .is_err()
                {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

impl RunningProcess {
    /// Waits for the process to exit while checking cancellation every 20 ms.
    ///
    /// `stop()` kills the child through the shared [`ChildSlot`] so this loop wakes promptly.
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

/// Kills any child currently stored in `slot`. Never blocks on process waiting.
pub fn kill_child(slot: &ChildSlot) {
    if let Ok(mut guard) = slot.lock()
        && let Some(child) = guard.as_mut()
    {
        let _ = child.kill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use less_minecraft::{AuthInfo, LaunchOptions, LaunchPaths};

    #[cfg(unix)]
    #[test]
    fn spawns_directly_and_streams_both_output_streams() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!(
            "less-launch-process-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let script = root.join("fake-java");
        fs::write(
            &script,
            "#!/bin/sh\necho \"out:$@\"\necho \"err-line\" >&2\nexit 3\n",
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        let slot: ChildSlot = Arc::new(Mutex::new(None));
        let (tx, rx) = std::sync::mpsc::channel();
        let command = LaunchCommand {
            java: script,
            jvm_args: vec![],
            main_class: "Main".into(),
            game_args: vec!["arg1".into()],
            classpath: Vec::new(),
        };
        let running = spawn_game(&command, &root, slot.clone(), tx, None).unwrap();
        let exit = running
            .wait(Arc::new(AtomicBool::new(false)))
            .unwrap()
            .unwrap();
        assert_eq!(exit.code, Some(3));
        assert!(!exit.success);
        let mut messages = Vec::new();
        while let Ok(update) = rx.try_recv() {
            messages.push(update.message);
        }
        assert!(messages.iter().any(|m| m.contains("out:") && m.contains("arg1")));
        assert!(messages.iter().any(|m| m.contains("err-line")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn exit_descriptions_include_codes() {
        assert_eq!(
            ProcessExit {
                code: Some(0),
                success: true
            }
            .describe(),
            "exited normally with code 0"
        );
        assert_eq!(
            ProcessExit {
                code: Some(1),
                success: false
            }
            .describe(),
            "exited with code 1"
        );
    }

    #[allow(dead_code)]
    fn _launch_options_compile(paths: LaunchPaths) -> LaunchOptions {
        LaunchOptions::new("1.21.4", paths).with_auth(AuthInfo::offline("Steve", "uuid"))
    }
}
