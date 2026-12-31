//! Resolves build version metadata from environment variables and Cargo profile.

use std::env;

include!("src/format.rs");

/// Trims whitespace and turns non-empty text into an owned string.
///
/// # Arguments
///
/// * `raw` - Environment variable value or other text to trim.
///
/// # Returns
///
/// `Some(trimmed)` when the trimmed text is not empty, otherwise `None`.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(non_empty(" 1.2.3 "), Some("1.2.3".to_string()));
/// assert_eq!(non_empty("   "), None);
/// ```
fn non_empty(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// Resolves the build version from environment overrides, GitHub tags or Cargo metadata.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The normalized core version string used for `LESS_VERSION_CORE`.
///
/// # Examples
///
/// ```rust,ignore
/// let version = resolve_version();
/// assert!(!version.is_empty());
/// ```
fn resolve_version() -> String {
    if let Some(value) = non_empty(&env::var("LESS_LAUNCHER_VERSION").unwrap_or_default()) {
        return normalize_version(&value);
    }
    let is_tag = env::var("GITHUB_REF_TYPE")
        .map(|value| value.trim().eq_ignore_ascii_case("tag"))
        .unwrap_or(false);
    if is_tag
        && let Some(tag) = non_empty(&env::var("GITHUB_REF_NAME").unwrap_or_default())
    {
        return normalize_version(&tag);
    }
    normalize_version(&env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into()))
}

/// Resolves the normalized build environment from overrides or the Cargo profile.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The normalized environment label used for `LESS_VERSION_ENV`.
///
/// # Examples
///
/// ```rust,ignore
/// let environment = resolve_environment();
/// assert!(!environment.is_empty());
/// ```
fn resolve_environment() -> String {
    if let Some(value) = non_empty(&env::var("LESS_LAUNCHER_BUILD_ENV").unwrap_or_default()) {
        return normalize_environment(&value);
    }
    let profile = env::var("PROFILE").unwrap_or_default();
    match profile.trim().to_ascii_lowercase().as_str() {
        "release" => "production".to_string(),
        "debug" => "development".to_string(),
        other if !other.is_empty() => normalize_environment(other),
        _ => "development".to_string(),
    }
}

/// Emits Cargo build-script directives and compile-time version environment variables.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// Nothing; writes `cargo:rerun-if-*` and `cargo:rustc-env=*` lines to stdout.
///
/// # Examples
///
/// ```rust,ignore
/// main();
/// ```
fn main() {
    for variable in [
        "LESS_LAUNCHER_VERSION",
        "LESS_LAUNCHER_BUILD_ENV",
        "GITHUB_REF_TYPE",
        "GITHUB_REF_NAME",
        "CARGO_PKG_VERSION",
        "PROFILE",
    ] {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    println!("cargo:rerun-if-changed=src/format.rs");

    let version = resolve_version();
    let environment = resolve_environment();
    let display = format_display_version(&version, &environment);
    println!("cargo:rustc-env=LESS_VERSION_CORE={version}");
    println!("cargo:rustc-env=LESS_VERSION_ENV={environment}");
    println!("cargo:rustc-env=LESS_VERSION_DISPLAY={display}");
}
