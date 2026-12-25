/// Fine-grained stage shown in progress updates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchStage {
    Idle,
    Preparing,
    Downloading,
    Verifying,
    Extracting,
    Installing,
    Starting,
    Running,
}

impl LaunchStage {
    /// English label used in logs and as a base for localized UI copy.
    pub const fn label(self) -> &'static str {
        match self {
            LaunchStage::Idle => "Idle",
            LaunchStage::Preparing => "Preparing",
            LaunchStage::Downloading => "Downloading",
            LaunchStage::Verifying => "Verifying",
            LaunchStage::Extracting => "Extracting",
            LaunchStage::Installing => "Installing",
            LaunchStage::Starting => "Starting JVM",
            LaunchStage::Running => "Running",
        }
    }

    /// `true` only while network bytes are actively being transferred.
    pub const fn is_network(self) -> bool {
        matches!(self, LaunchStage::Downloading)
    }
}
