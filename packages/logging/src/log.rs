use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use less_core::LogLevel;
use less_error::Result;

/// Thread-safe append-only log file factory shared by worker and game output threads.
#[derive(Clone, Debug)]
pub struct LogFactory {
    file: Arc<Mutex<File>>,
    path: PathBuf,
}

impl LogFactory {
    /// Creates (or truncates) a log file at `path`, creating parent directories if needed.
    pub fn new(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| {
                less_error::Error::Other(format!(
                    "cannot create log directory {}: {err}",
                    parent.display()
                ))
            })?;
        }
        let file = File::create(&path).map_err(|err| {
            less_error::Error::Other(format!("cannot create log file {}: {err}", path.display()))
        })?;
        Ok(LogFactory {
            file: Arc::new(Mutex::new(file)),
            path,
        })
    }

    /// Path of the log file on disk.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Creates an area-scoped handle such as `[Game]` or `[Launcher]`.
    ///
    /// Area names may be passed with or without brackets; the bracket form is used in log lines.
    pub fn create(&self, area: &str) -> Log {
        Log {
            file: self.file.clone(),
            prefix: normalize_area(area),
        }
    }

    /// Writes a fully formatted line without adding an area prefix.
    pub fn write_raw(&self, level: LogLevel, message: &str) {
        write_line(&self.file, level, message);
    }
}

/// Area-scoped log handle returned by [`LogFactory::create`].
#[derive(Clone, Debug)]
pub struct Log {
    file: Arc<Mutex<File>>,
    prefix: String,
}

impl Log {
    /// Area prefix including brackets, or an empty string for the root handle.
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Formats `message` the same way it is written to the log file (including the area prefix).
    pub fn format(&self, message: &str) -> String {
        if self.prefix.is_empty() {
            message.to_string()
        } else {
            format!("{} {message}", self.prefix)
        }
    }

    /// Writes a line for `level` with the area prefix.
    pub fn log(&self, level: LogLevel, message: &str) {
        write_line(&self.file, level, &self.format(message));
    }

    /// Writes a line that is already fully prefixed/formatted.
    pub fn raw(&self, level: LogLevel, message: &str) {
        write_line(&self.file, level, message);
    }

    /// Writes an info line.
    pub fn info(&self, message: &str) {
        self.log(LogLevel::Info, message);
    }

    /// Writes a warning line.
    pub fn warn(&self, message: &str) {
        self.log(LogLevel::Warn, message);
    }

    /// Writes an error line.
    pub fn error(&self, message: &str) {
        self.log(LogLevel::Error, message);
    }
}

fn normalize_area(area: &str) -> String {
    let trimmed = area.trim();
    if trimmed.is_empty() {
        String::new()
    } else if trimmed.starts_with('[') && trimmed.ends_with(']') {
        trimmed.to_string()
    } else {
        format!("[{trimmed}]")
    }
}

fn write_line(file: &Arc<Mutex<File>>, level: LogLevel, message: &str) {
    if let Ok(mut file) = file.lock() {
        let _ = writeln!(file, "[{}] {message}", level.label());
    }
}

#[cfg(test)]
#[path = "test_log.rs"]
mod tests;
