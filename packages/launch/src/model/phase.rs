/// Seconds between two launch steps in the legacy simulated flow.
pub const STEP_DELAY: f64 = 0.9;

/// High-level launch phase kept compatible with the existing UI flow:
/// `Preparing -> Resources -> StartingJvm -> Running`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchPhase {
    Idle,
    Preparing,
    Resources,
    StartingJvm,
    Running,
}

impl LaunchPhase {
    pub const fn progress(self) -> u8 {
        match self {
            LaunchPhase::Idle => 0,
            LaunchPhase::Preparing => 25,
            LaunchPhase::Resources => 55,
            LaunchPhase::StartingJvm => 85,
            LaunchPhase::Running => 100,
        }
    }

    pub const fn status_label(self) -> &'static str {
        match self {
            LaunchPhase::Idle => "Sẵn sàng",
            LaunchPhase::Preparing => "Đang chuẩn bị...",
            LaunchPhase::Resources => "Đang tải tài nguyên...",
            LaunchPhase::StartingJvm => "Đang khởi chạy JVM...",
            LaunchPhase::Running => "Đang chạy",
        }
    }

    pub const fn button_label(self) -> &'static str {
        match self {
            LaunchPhase::Idle => "Khởi chạy",
            LaunchPhase::Preparing => "Đang chuẩn bị...",
            LaunchPhase::Resources => "Đang tải...",
            LaunchPhase::StartingJvm => "Đang khởi chạy...",
            LaunchPhase::Running => "Dừng",
        }
    }

    pub const fn is_busy(self) -> bool {
        matches!(self, LaunchPhase::Preparing | LaunchPhase::Resources | LaunchPhase::StartingJvm)
    }

    pub const fn is_running(self) -> bool {
        matches!(self, LaunchPhase::Running)
    }
}
