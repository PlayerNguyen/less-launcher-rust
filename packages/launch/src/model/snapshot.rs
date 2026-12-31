use crate::model::LaunchStage;

/// Point-in-time download/launch progress.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressSnapshot {
    pub stage: LaunchStage,
    pub completed_bytes: u64,
    pub total_bytes: u64,
    /// Network speed from the sliding window; `None` outside network transfer stages.
    pub speed_bytes_per_sec: Option<f64>,
    /// Estimated seconds remaining when speed is positive.
    pub eta_seconds: Option<f64>,
}

impl ProgressSnapshot {
    /// Returns the completion percentage when the total byte count is known.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `Some(percent)` clamped to `0..=100`, or `None` when `total_bytes` is zero.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let percent = snapshot.percent();
    /// ```
    pub fn percent(&self) -> Option<f64> {
        (self.total_bytes > 0).then(|| {
            (self.completed_bytes as f64 / self.total_bytes as f64 * 100.0).clamp(0.0, 100.0)
        })
    }

    /// Returns the completion ratio in the range `0.0..=1.0`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A clamped float ratio, or `0.0` when `total_bytes` is zero.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let ratio = snapshot.ratio();
    /// ```
    pub fn ratio(&self) -> f32 {
        if self.total_bytes == 0 {
            return 0.0;
        }
        (self.completed_bytes as f64 / self.total_bytes as f64).clamp(0.0, 1.0) as f32
    }

    /// Returns the remaining bytes to download or process.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `total_bytes - completed_bytes`, saturating at zero.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let remaining = snapshot.remaining_bytes();
    /// ```
    pub fn remaining_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.completed_bytes)
    }
}

/// Formats bytes using decimal-ish binary units (`152.3 MB`).
///
/// # Arguments
///
/// * `bytes` - Number of bytes to format.
///
/// # Returns
///
/// A human-readable size string using `B`, `KB`, `MB` or `GB` units.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(format_bytes(2 * 1024 * 1024), "2.0 MB");
/// ```
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let value = bytes as f64;
    if value >= GB {
        format!("{:.2} GB", value / GB)
    } else if value >= MB {
        format!("{:.1} MB", value / MB)
    } else if value >= KB {
        format!("{:.1} KB", value / KB)
    } else {
        format!("{bytes} B")
    }
}

/// Formats a speed in bytes/second.
///
/// # Arguments
///
/// * `bytes_per_sec` - Transfer speed in bytes per second.
///
/// # Returns
///
/// A human-readable speed string with a `/s` suffix.
///
/// # Examples
///
/// ```rust,ignore
/// let label = format_speed(1_048_576.0);
/// ```
pub fn format_speed(bytes_per_sec: f64) -> String {
    format!("{}/s", format_bytes(bytes_per_sec.max(0.0).round() as u64))
}

/// Formats an ETA duration compactly.
///
/// # Arguments
///
/// * `seconds` - Number of seconds remaining.
///
/// # Returns
///
/// A compact duration string such as `45s`, `3m 05s` or `1h 02m`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = format_eta(125.0);
/// ```
pub fn format_eta(seconds: f64) -> String {
    let seconds = seconds.max(0.0).round() as u64;
    if seconds >= 3600 {
        format!("{}h {:02}m", seconds / 3600, (seconds % 3600) / 60)
    } else if seconds >= 60 {
        format!("{}m {:02}s", seconds / 60, seconds % 60)
    } else {
        format!("{seconds}s")
    }
}
