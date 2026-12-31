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
    ///
    /// # Arguments
    ///
    /// * `path` - Filesystem path of the log file to create or truncate; accepts any value convertible into a `PathBuf`.
    ///
    /// # Returns
    ///
    /// A `Result` containing the initialized [`LogFactory`] handle on success, or an error when directories or the file cannot be created.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let factory = LogFactory::new("logs/launcher.log")?;
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A borrowed path slice pointing at the log file location.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let path = factory.path();
    /// ```
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Creates an area-scoped handle such as `[Game]` or `[Launcher]`.
    ///
    /// Area names may be passed with or without brackets; the bracket form is used in log lines.
    ///
    /// # Arguments
    ///
    /// * `area` - Area label without or with surrounding brackets, such as `"Game"` or `"[Launcher]"`.
    ///
    /// # Returns
    ///
    /// A cloned [`Log`] handle sharing the same underlying log file with the normalized area prefix.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let game_log = factory.create("Game");
    /// ```
    pub fn create(&self, area: &str) -> Log {
        Log {
            file: self.file.clone(),
            prefix: normalize_area(area),
        }
    }

    /// Writes a fully formatted line without adding an area prefix.
    ///
    /// # Arguments
    ///
    /// * `level` - Severity level used for the line prefix.
    /// * `message` - Fully formatted log message to append as-is.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the line is appended to the underlying log file.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// factory.write_raw(LogLevel::Info, "[Launcher] started");
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The normalized area prefix string, such as `"[Game]"`, or an empty slice when no area was set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let prefix = game_log.prefix();
    /// ```
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Formats `message` the same way it is written to the log file (including the area prefix).
    ///
    /// # Arguments
    ///
    /// * `message` - Raw log message to format.
    ///
    /// # Returns
    ///
    /// The formatted line without the level tag, prefixed with the area prefix when one is present.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let line = game_log.format("loading world");
    /// ```
    pub fn format(&self, message: &str) -> String {
        if self.prefix.is_empty() {
            message.to_string()
        } else {
            format!("{} {message}", self.prefix)
        }
    }

    /// Writes a line for `level` with the area prefix.
    ///
    /// # Arguments
    ///
    /// * `level` - Severity level used for the line prefix.
    /// * `message` - Raw log message that will be formatted with the area prefix.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the formatted line is appended to the underlying log file.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// game_log.log(LogLevel::Info, "loading world");
    /// ```
    pub fn log(&self, level: LogLevel, message: &str) {
        write_line(&self.file, level, &self.format(message));
    }

    /// Writes a line that is already fully prefixed/formatted.
    ///
    /// # Arguments
    ///
    /// * `level` - Severity level used for the line prefix.
    /// * `message` - Fully formatted log message to append unchanged.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the line is appended to the underlying log file.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// game_log.raw(LogLevel::Info, "[Game] loading world");
    /// ```
    pub fn raw(&self, level: LogLevel, message: &str) {
        write_line(&self.file, level, message);
    }

    /// Writes an info line.
    ///
    /// # Arguments
    ///
    /// * `message` - Raw log message that will be formatted with the area prefix.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the info line is appended to the underlying log file.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// game_log.info("loading world");
    /// ```
    pub fn info(&self, message: &str) {
        self.log(LogLevel::Info, message);
    }

    /// Writes a warning line.
    ///
    /// # Arguments
    ///
    /// * `message` - Raw log message that will be formatted with the area prefix.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the warning line is appended to the underlying log file.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// game_log.warn("missing asset");
    /// ```
    pub fn warn(&self, message: &str) {
        self.log(LogLevel::Warn, message);
    }

    /// Writes an error line.
    ///
    /// # Arguments
    ///
    /// * `message` - Raw log message that will be formatted with the area prefix.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the error line is appended to the underlying log file.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// game_log.error("failed to launch");
    /// ```
    pub fn error(&self, message: &str) {
        self.log(LogLevel::Error, message);
    }
}

/// Normalizes an area label into its bracketed log prefix form.
///
/// # Arguments
///
/// * `area` - Area label possibly with surrounding whitespace or existing brackets.
///
/// # Returns
///
/// An empty string when `area` is blank, the trimmed bracketed label, or the trimmed label wrapped in brackets.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(normalize_area("Game"), "[Game]");
/// ```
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

/// Appends one level-tagged line to a shared log file under a mutex.
///
/// # Arguments
///
/// * `file` - Shared mutex-protected log file handle to write into.
/// * `level` - Severity level used for the line tag.
/// * `message` - Formatted message text to write after the level tag.
///
/// # Returns
///
/// Nothing is returned; the line is written to the file and write/lock errors are ignored.
///
/// # Examples
///
/// ```rust,ignore
/// write_line(&factory.file, LogLevel::Info, "[Game] loading world");
/// ```
fn write_line(file: &Arc<Mutex<File>>, level: LogLevel, message: &str) {
    if let Ok(mut file) = file.lock() {
        let _ = writeln!(file, "[{}] {message}", level.label());
    }
}

#[cfg(test)]
#[path = "test_log.rs"]
mod tests;
