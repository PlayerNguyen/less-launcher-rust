//! Public launch model types shared by the worker, session and UI.

use std::collections::HashMap;
use std::path::PathBuf;

use less_core::{Instance, Loader, LogLevel};
use less_minecraft::Platform;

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

/// How a [`LaunchUpdate`] affects the UI/log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchUpdateKind {
    /// An informational/log line.
    Log,
    /// The game process has just launched (emits the launch-success toast once).
    Started,
    /// A throttled progress sample; does not add a console line.
    Progress,
    /// Launch finished or process exited normally/with a handled code.
    Finished,
    /// Launch failed with a clear error.
    Failed,
}

/// Update sent from the worker thread and drained by [`crate::LaunchSession::poll`].
#[derive(Clone, Debug, PartialEq)]
pub struct LaunchUpdate {
    pub phase: LaunchPhase,
    pub level: LogLevel,
    pub message: String,
    pub kind: LaunchUpdateKind,
    pub progress: Option<ProgressSnapshot>,
}

impl LaunchUpdate {
    pub fn log(phase: LaunchPhase, level: LogLevel, message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase,
            level,
            message: message.into(),
            kind: LaunchUpdateKind::Log,
            progress: None,
        }
    }

    /// The one-time event emitted when the Java process was spawned successfully.
    pub fn started(phase: LaunchPhase, message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase,
            level: LogLevel::Info,
            message: message.into(),
            kind: LaunchUpdateKind::Started,
            progress: None,
        }
    }

    pub fn progress(phase: LaunchPhase, progress: ProgressSnapshot) -> Self {
        LaunchUpdate {
            phase,
            level: LogLevel::Info,
            message: String::new(),
            kind: LaunchUpdateKind::Progress,
            progress: Some(progress),
        }
    }

    pub fn finished(phase: LaunchPhase, level: LogLevel, message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase,
            level,
            message: message.into(),
            kind: LaunchUpdateKind::Finished,
            progress: None,
        }
    }

    pub fn failed(message: impl Into<String>) -> Self {
        LaunchUpdate {
            phase: LaunchPhase::Idle,
            level: LogLevel::Error,
            message: message.into(),
            kind: LaunchUpdateKind::Failed,
            progress: None,
        }
    }

    pub fn is_progress(&self) -> bool {
        self.kind == LaunchUpdateKind::Progress
    }
}

/// Official-looking endpoints; all are configurable for mirrors and tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchEndpoints {
    pub manifest_url: String,
    pub resources_base_url: String,
    pub libraries_base_url: String,
    /// Mojang's official Java runtime product manifest (`all.json`).
    pub java_runtime_manifest_url: String,
    /// Fallback JRE provider API (Eclipse Adoptium).
    pub adoptium_api_base_url: String,
}

impl Default for LaunchEndpoints {
    fn default() -> Self {
        LaunchEndpoints {
            manifest_url: less_minecraft::endpoints::VERSION_MANIFEST_URL.to_string(),
            resources_base_url: less_minecraft::endpoints::RESOURCES_BASE_URL.to_string(),
            libraries_base_url: less_minecraft::endpoints::LIBRARIES_BASE_URL.to_string(),
            java_runtime_manifest_url:
                "https://piston-meta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json"
                    .to_string(),
            adoptium_api_base_url: less_jre::Adoptium::API_BASE_URL.to_string(),
        }
    }
}

/// Microsoft OAuth endpoints used by the device-code flow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicrosoftAuthConfig {
    pub client_id: String,
    pub device_code_url: String,
    pub token_url: String,
    pub xbox_live_url: String,
    pub xsts_url: String,
    pub minecraft_login_url: String,
    pub minecraft_profile_url: String,
}

impl Default for MicrosoftAuthConfig {
    fn default() -> Self {
        MicrosoftAuthConfig {
            client_id: std::env::var("LESS_LAUNCHER_MS_CLIENT_ID").unwrap_or_default(),
            device_code_url: "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode"
                .into(),
            token_url: "https://login.microsoftonline.com/consumers/oauth2/v2.0/token".into(),
            xbox_live_url: "https://user.auth.xboxlive.com/user/authenticate".into(),
            xsts_url: "https://xsts.auth.xboxlive.com/xsts/authorize".into(),
            minecraft_login_url: "https://api.minecraftservices.com/authentication/login_with_xbox"
                .into(),
            minecraft_profile_url: "https://api.minecraftservices.com/minecraft/profile".into(),
        }
    }
}

/// How the player authenticates for this launch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchAuth {
    /// Offline-mode credentials.
    Offline { username: String, uuid: String },
    /// Already-authenticated Microsoft/Xbox/Minecraft account.
    Microsoft {
        username: String,
        uuid: String,
        access_token: String,
        xuid: String,
        client_id: String,
    },
    /// Start the Microsoft device-code flow on the worker thread and log the user code.
    MicrosoftDeviceFlow,
}

impl LaunchAuth {
    /// Builds offline credentials for a username/uuid pair.
    pub fn offline(username: impl Into<String>, uuid: impl Into<String>) -> Self {
        LaunchAuth::Offline {
            username: username.into(),
            uuid: uuid.into(),
        }
    }
}

/// Complete launch request built by the UI or tests.
#[derive(Clone, Debug)]
pub struct LaunchRequest {
    pub instance: Instance,
    pub auth: LaunchAuth,
    /// Explicit Java executable from the active Java profile, if any.
    pub java_path: Option<PathBuf>,
    /// Override for the shared AppData root (tests/dev; `None` uses `app_data_dir()`).
    pub data_root: Option<PathBuf>,
    pub endpoints: LaunchEndpoints,
    pub microsoft: MicrosoftAuthConfig,
    /// Target platform used for rule evaluation (defaults to the current host).
    pub platform: Option<Platform>,
    pub resolution: Option<(u32, u32)>,
    pub jvm_args: Vec<String>,
    pub extra_game_args: Vec<String>,
    pub ram_mb: u32,
    /// Re-hash existing cached game/runtime files on every launch. Defaults to `false`.
    pub verify_every_launch: bool,
}

impl LaunchRequest {
    /// Creates a request for `instance` with secure defaults (offline auth, current platform).
    pub fn new(instance: Instance, auth: LaunchAuth) -> Self {
        let ram_mb = u32::from(instance.ram_gb.max(1)) * 1024;
        LaunchRequest {
            instance,
            auth,
            java_path: None,
            data_root: None,
            endpoints: LaunchEndpoints::default(),
            microsoft: MicrosoftAuthConfig::default(),
            platform: None,
            resolution: None,
            jvm_args: Vec::new(),
            extra_game_args: Vec::new(),
            ram_mb,
            verify_every_launch: false,
        }
    }

    pub fn with_data_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.data_root = Some(root.into());
        self
    }

    pub fn with_java_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.java_path = Some(path.into());
        self
    }

    pub fn with_endpoints(mut self, endpoints: LaunchEndpoints) -> Self {
        self.endpoints = endpoints;
        self
    }

    pub fn with_microsoft_config(mut self, config: MicrosoftAuthConfig) -> Self {
        self.microsoft = config;
        self
    }

    pub fn with_platform(mut self, platform: Platform) -> Self {
        self.platform = Some(platform);
        self
    }

    pub fn with_resolution(mut self, width: u32, height: u32) -> Self {
        self.resolution = Some((width, height));
        self
    }

    pub fn with_jvm_args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.jvm_args = args.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_ram_mb(mut self, ram_mb: u32) -> Self {
        self.ram_mb = ram_mb;
        self
    }

    /// Enables or disables re-hashing cached files on every launch (default: disabled).
    pub fn with_verify_every_launch(mut self, verify: bool) -> Self {
        self.verify_every_launch = verify;
        self
    }

    /// Feature flags map for the target platform (empty unless customized).
    pub fn feature_map(&self) -> HashMap<String, bool> {
        self.platform
            .as_ref()
            .map(|platform| platform.features.clone())
            .unwrap_or_default()
    }

    /// Human-readable loader name for logs.
    pub fn loader(&self) -> Loader {
        self.instance.loader
    }
}
