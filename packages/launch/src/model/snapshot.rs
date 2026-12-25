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
    pub fn percent(&self) -> Option<f64> {
        (self.total_bytes > 0).then(|| {
            (self.completed_bytes as f64 / self.total_bytes as f64 * 100.0).clamp(0.0, 100.0)
        })
    }

    pub fn ratio(&self) -> f32 {
        if self.total_bytes == 0 {
            return 0.0;
        }
        (self.completed_bytes as f64 / self.total_bytes as f64).clamp(0.0, 1.0) as f32
    }

    pub fn remaining_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.completed_bytes)
    }
}

/// Formats bytes using decimal-ish binary units (`152.3 MB`).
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
pub fn format_speed(bytes_per_sec: f64) -> String {
    format!("{}/s", format_bytes(bytes_per_sec.max(0.0).round() as u64))
}

/// Formats an ETA duration compactly.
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
