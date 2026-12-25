//! Persistent game/launcher log file under `<root>/logs/client.log`.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use less_core::LogLevel;
use less_error::Result;

use crate::error::io_context;

/// Thread-safe append-only log file shared by the launch worker and game stdout/stderr readers.
#[derive(Clone, Debug)]
pub struct LogFile {
    file: Arc<Mutex<File>>,
    path: PathBuf,
}

impl LogFile {
    /// Creates (or truncates) a log file at `path`, creating parent directories if needed.
    pub fn create(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| io_context("cannot create log directory", parent, &err))?;
        }
        let file = File::create(&path)
            .map_err(|err| io_context("cannot create log file", &path, &err))?;
        Ok(LogFile {
            file: Arc::new(Mutex::new(file)),
            path,
        })
    }

    /// Path of the log file on disk.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Appends one formatted line prefixed with its log level.
    pub fn append(&self, level: LogLevel, message: &str) {
        if let Ok(mut file) = self.file.lock() {
            let _ = writeln!(file, "[{}] {message}", level.label());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_file_and_appends_level_prefixed_lines() {
        let root = std::env::temp_dir().join(format!(
            "less-launch-log-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let log = LogFile::create(root.join("logs/client.log")).unwrap();
        log.append(LogLevel::Info, "[Launcher] hello");
        log.append(LogLevel::Warn, "[Game] stderr line");
        let text = fs::read_to_string(log.path()).unwrap();
        assert_eq!(
            text,
            "[INFO] [Launcher] hello\n[WARN] [Game] stderr line\n"
        );
        let _ = fs::remove_dir_all(&root);
    }
}
