use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread;

use less_core::LogLevel;
use less_error::{Error, Result};
use less_logging::Log;
use less_minecraft::LaunchCommand;

use crate::error::{context, io_context};
use crate::model::{LaunchPhase, LaunchUpdate};

use super::{ChildSlot, RunningProcess};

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
