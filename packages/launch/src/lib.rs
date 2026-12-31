//! Manifest-driven Minecraft Java Edition launch flow for Less Launcher.
//!
//! The UI thread only starts/polls/stops [`LaunchSession`]; every network request, checksum,
//! file write, native extraction, runtime installation and game process runs on a worker thread.
//! All files live under one AppData root resolved by [`less_core::app_data_dir`].

/// Asset planning helpers.
pub mod assets {
    pub use crate::plan::{asset_object_tasks, base_tasks, known_total_bytes};
    pub use less_minecraft::{AssetIndex, AssetObject};
}

/// Authentication (re-exported from `less-auth`).
pub mod auth {
    pub use less_auth::*;
}
/// Launch command building (re-exported from `less-minecraft`).
pub mod command {
    pub use less_minecraft::{
        AuthInfo, LaunchCommand, LaunchOptions, LaunchPaths, build_launch_command,
    };
}
/// Streaming downloads with checksum verification and progress.
pub mod download;
/// Error and cancellation helpers.
pub mod error;
/// Fabric loader profile resolution.
pub mod fabric;
/// Forge and NeoForge installer-driven loader resolution.
pub mod modded;
/// Shared loader profile and vanilla parent resolution.
pub mod profile;
/// Headless loader installer support.
pub mod installer;
/// Loader/profile validation.
pub mod loader;
/// macOS legacy color fix for pre-1.6 Minecraft versions.
mod legacy_macos;
/// Maven coordinate helpers (re-exported from `less-minecraft`).
pub mod maven {
    pub use less_minecraft::MavenCoordinate;
}
/// Version merging helpers (re-exported from `less-minecraft`).
pub mod merge {
    pub use less_minecraft::resolve::{merge_child_with_parent, resolve_inheritance};
}
/// Public launch model types.
pub mod model;
/// Safe native library extraction.
pub mod natives;
/// AppData layout and path safety (re-exported from `less-paths`).
pub mod paths {
    pub use less_paths::*;
}
/// Launch planning and download task lists.
pub mod plan;
/// Process spawning, streaming output and exit handling.
pub mod process;
/// Sliding-window speed and atomics-backed progress.
pub mod progress;
/// Worker-side progress reporter.
pub mod reporter;
/// Rule evaluation helpers (re-exported from `less-minecraft`).
pub mod rules {
    pub use less_minecraft::rules::allows;
    pub use less_minecraft::Rule;
}
/// Java runtime resolution and installation.
pub mod runtime;
/// Non-blocking session and background worker orchestration.
pub mod session;

pub use auth::{
    DeviceCodeResponse, MinecraftProfile, MicrosoftAuthenticator,
    MicrosoftSession, auth_for_account, resolve_auth,
};
pub use model::{
    LaunchAuth, LaunchEndpoints, LaunchPhase, LaunchRequest, LaunchStage, LaunchUpdate,
    LaunchUpdateKind, MicrosoftAuthConfig, ProgressSnapshot, STEP_DELAY, format_bytes, format_eta,
    format_speed,
};
pub use less_logging::{Log, LogFactory};
pub use paths::{AppPaths, safe_join};
pub use progress::{ByteCounters, EventThrottle, ProgressTracker, SpeedWindow};
pub use session::LaunchSession;

pub use less_error::{Error, Result};

#[cfg(test)]
#[path = "test_lib.rs"]
mod tests;
