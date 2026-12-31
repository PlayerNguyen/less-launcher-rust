use less_auth::AuthObserver;
use less_core::LogLevel;

use crate::model::{LaunchPhase, LaunchUpdate};

use super::Reporter;

impl Reporter {
    /// Sends a small helper log line and writes it to the attached log file.
    ///
    /// # Arguments
    ///
    /// * `level` - Log severity for the message.
    /// * `message` - Message text, any string-like value.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the line is logged and sent as a `LaunchUpdate`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.log(LogLevel::Info, "loading libraries");
    /// ```
    pub fn log(&self, level: LogLevel, message: impl Into<String>) {
        let message = message.into();
        self.write_log(level, &message);
        let _ = self
            .tx
            .send(LaunchUpdate::log(self.phase, level, message));
    }

    /// Sends the one-time "game started" event for the current phase.
    ///
    /// # Arguments
    ///
    /// * `message` - Message text, any string-like value.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the message is logged and a `Started` update is sent.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.started("Game started");
    /// ```
    pub fn started(&self, message: impl Into<String>) {
        let message = message.into();
        self.write_log(LogLevel::Info, &message);
        let _ = self
            .tx
            .send(LaunchUpdate::started(self.phase, message));
    }

    /// Sends a terminal finished update and writes it to the log file.
    ///
    /// # Arguments
    ///
    /// * `phase` - Final launch phase to report.
    /// * `level` - Log severity for the message.
    /// * `message` - Message text, any string-like value.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the message is logged and a `Finished` update is sent.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.finished(LaunchPhase::Idle, LogLevel::Info, "Done");
    /// ```
    pub fn finished(&self, phase: LaunchPhase, level: LogLevel, message: impl Into<String>) {
        let message = message.into();
        self.write_log(level, &message);
        let _ = self
            .tx
            .send(LaunchUpdate::finished(phase, level, message));
    }

    /// Sends a terminal failed update and writes it to the log file as an error.
    ///
    /// # Arguments
    ///
    /// * `message` - Error message text, any string-like value.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the error is logged and a `Failed` update is sent.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.failed("launch failed");
    /// ```
    pub fn failed(&self, message: impl Into<String>) {
        let message = message.into();
        self.write_log(LogLevel::Error, &message);
        let _ = self.tx.send(LaunchUpdate::failed(message));
    }

    /// Sends a raw update.
    ///
    /// # Arguments
    ///
    /// * `update` - Update value to send on the channel.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the update is sent and send errors are ignored.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// reporter.send(LaunchUpdate::progress(LaunchPhase::Resources, snapshot));
    /// ```
    pub fn send(&self, update: LaunchUpdate) {
        let _ = self.tx.send(update);
    }
}

impl AuthObserver for Reporter {
    /// Forwards an auth observer log message through the reporter's log method.
    ///
    /// # Arguments
    ///
    /// * `level` - Log severity for the message.
    /// * `message` - Borrowed message text to forward.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the message is logged and sent as an update.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// AuthObserver::log(&reporter, LogLevel::Info, "authenticated");
    /// ```
    fn log(&self, level: LogLevel, message: &str) {
        Reporter::log(self, level, message.to_string());
    }
}
