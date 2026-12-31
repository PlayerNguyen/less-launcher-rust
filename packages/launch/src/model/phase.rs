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
    /// Returns the coarse progress percentage associated with this phase.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A percentage from `0` to `100` representing this phase.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// assert_eq!(LaunchPhase::Resources.progress(), 55);
    /// ```
    pub const fn progress(self) -> u8 {
        match self {
            LaunchPhase::Idle => 0,
            LaunchPhase::Preparing => 25,
            LaunchPhase::Resources => 55,
            LaunchPhase::StartingJvm => 85,
            LaunchPhase::Running => 100,
        }
    }

    /// Returns the localized status text shown for this phase.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A static status label describing the current phase.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let label = LaunchPhase::Running.status_label();
    /// ```
    pub const fn status_label(self) -> &'static str {
        match self {
            LaunchPhase::Idle => "Sẵn sàng",
            LaunchPhase::Preparing => "Đang chuẩn bị...",
            LaunchPhase::Resources => "Đang tải tài nguyên...",
            LaunchPhase::StartingJvm => "Đang khởi chạy JVM...",
            LaunchPhase::Running => "Đang chạy",
        }
    }

    /// Returns the localized label for the primary launch button in this phase.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A static button label such as the launch action or stop action.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let label = LaunchPhase::Idle.button_label();
    /// ```
    pub const fn button_label(self) -> &'static str {
        match self {
            LaunchPhase::Idle => "Khởi chạy",
            LaunchPhase::Preparing => "Đang chuẩn bị...",
            LaunchPhase::Resources => "Đang tải...",
            LaunchPhase::StartingJvm => "Đang khởi chạy...",
            LaunchPhase::Running => "Dừng",
        }
    }

    /// Reports whether the phase is in a transient launch state.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `true` for preparing, resources and starting-JVM phases, otherwise `false`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// assert!(LaunchPhase::Preparing.is_busy());
    /// ```
    pub const fn is_busy(self) -> bool {
        matches!(self, LaunchPhase::Preparing | LaunchPhase::Resources | LaunchPhase::StartingJvm)
    }

    /// Reports whether the game process is currently running.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `true` only for the `Running` phase.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// assert!(LaunchPhase::Running.is_running());
    /// ```
    pub const fn is_running(self) -> bool {
        matches!(self, LaunchPhase::Running)
    }
}
