//! Build version metadata resolved at compile time from the build environment.
//!
//! `LESS_LAUNCHER_VERSION` (or a GitHub tag ref) overrides the version, otherwise the
//! workspace `CARGO_PKG_VERSION` is used. `LESS_LAUNCHER_BUILD_ENV` overrides the build
//! environment, otherwise the Cargo profile decides between development and production.

mod format;

pub use format::{format_display_version, normalize_environment, normalize_version};

/// Core application version without a leading `v` or environment suffix.
pub const APP_VERSION: &str = env!("LESS_VERSION_CORE");

/// Normalized build environment, such as `development`, `staging` or `production`.
pub const BUILD_ENV: &str = env!("LESS_VERSION_ENV");

/// User-facing version string, such as `v0.0.1-dev` or `v1.2.3`.
pub const DISPLAY_VERSION: &str = env!("LESS_VERSION_DISPLAY");

/// Returns the core application version without a leading `v`.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The compile-time core version string, for example `0.0.1`.
///
/// # Examples
///
/// ```
/// assert!(!less_version::version().is_empty());
/// ```
pub fn version() -> &'static str {
    APP_VERSION
}

/// Returns the normalized build environment label.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The compile-time environment label such as `development`, `staging` or `production`.
///
/// # Examples
///
/// ```
/// assert!(!less_version::build_env().is_empty());
/// ```
pub fn build_env() -> &'static str {
    BUILD_ENV
}

/// Returns the user-facing version string shown in the UI.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The compile-time display version, for example `v0.0.1-dev`, including any environment suffix.
///
/// # Examples
///
/// ```
/// assert!(less_version::display().starts_with('v'));
/// ```
pub fn display() -> &'static str {
    DISPLAY_VERSION
}

#[cfg(test)]
mod test_lib;
