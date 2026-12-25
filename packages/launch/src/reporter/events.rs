use less_auth::AuthObserver;
use less_core::LogLevel;

use crate::model::{LaunchPhase, LaunchUpdate};

use super::Reporter;

impl Reporter {
    /// Sends a small helper log line and writes it to the attached log file.
    pub fn log(&self, level: LogLevel, message: impl Into<String>) {
        let message = message.into();
        self.write_log(level, &message);
        let _ = self
            .tx
            .send(LaunchUpdate::log(self.phase, level, message));
    }

    /// Sends the one-time "game started" event for the current phase.
    pub fn started(&self, message: impl Into<String>) {
        let message = message.into();
        self.write_log(LogLevel::Info, &message);
        let _ = self
            .tx
            .send(LaunchUpdate::started(self.phase, message));
    }

    /// Sends a terminal finished update and writes it to the log file.
    pub fn finished(&self, phase: LaunchPhase, level: LogLevel, message: impl Into<String>) {
        let message = message.into();
        self.write_log(level, &message);
        let _ = self
            .tx
            .send(LaunchUpdate::finished(phase, level, message));
    }

    /// Sends a terminal failed update and writes it to the log file as an error.
    pub fn failed(&self, message: impl Into<String>) {
        let message = message.into();
        self.write_log(LogLevel::Error, &message);
        let _ = self.tx.send(LaunchUpdate::failed(message));
    }

    /// Sends a raw update.
    pub fn send(&self, update: LaunchUpdate) {
        let _ = self.tx.send(update);
    }
}

impl AuthObserver for Reporter {
    fn log(&self, level: LogLevel, message: &str) {
        Reporter::log(self, level, message.to_string());
    }
}
