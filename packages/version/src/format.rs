// Pure helpers for normalizing build versions and environments.

/// Normalizes a version string by trimming whitespace and removing a leading `v`.
///
/// Empty values fall back to `0.0.0` so display strings are always valid.
///
/// # Arguments
///
/// * `raw` - Version text or release tag, optionally prefixed with `v`/`V` and padded with whitespace.
///
/// # Returns
///
/// The normalized core version without a leading `v`; returns `0.0.0` when `raw` is empty.
///
/// # Examples
///
/// ```
/// use less_version::normalize_version;
///
/// assert_eq!(normalize_version(" v1.2.3 "), "1.2.3");
/// assert_eq!(normalize_version(""), "0.0.0");
/// ```
pub fn normalize_version(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_v = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let version = without_v.trim();
    if version.is_empty() {
        "0.0.0".to_string()
    } else {
        version.to_string()
    }
}

/// Normalizes a build environment label into a lowercase slug.
///
/// Common aliases are canonicalized: `dev`/`debug` -> `development`,
/// `prod`/`release`/`stable` -> `production`, `stage` -> `staging`.
///
/// # Arguments
///
/// * `raw` - Build environment label such as `dev`, `release`, `staging` or a custom label.
///
/// # Returns
///
/// A lowercase ASCII slug with non-alphanumeric runs collapsed to `-` and common aliases mapped
/// to their canonical environment names.
///
/// # Examples
///
/// ```
/// use less_version::normalize_environment;
///
/// assert_eq!(normalize_environment("Release"), "production");
/// assert_eq!(normalize_environment("QA Preview"), "qa-preview");
/// ```
pub fn normalize_environment(raw: &str) -> String {
    let mut slug = String::new();
    let mut previous_dash = false;
    for character in raw.trim().to_ascii_lowercase().chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
            previous_dash = false;
        } else if !previous_dash && !slug.is_empty() {
            slug.push('-');
            previous_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    match slug.as_str() {
        "" | "dev" | "development" | "debug" | "local" => "development".to_string(),
        "prod" | "production" | "release" | "stable" => "production".to_string(),
        "stage" | "staging" => "staging".to_string(),
        other => other.to_string(),
    }
}

/// Builds the user-facing version string for a version and environment pair.
///
/// Production displays `v1.2.3`; other environments append a short suffix such as
/// `v1.2.3-dev` or `v1.2.3-staging`.
///
/// # Arguments
///
/// * `raw_version` - Raw core version or release tag, normalized before formatting.
/// * `raw_environment` - Raw build environment label, normalized before formatting.
///
/// # Returns
///
/// The display version with a leading `v` and environment suffix when not production.
///
/// # Examples
///
/// ```
/// use less_version::format_display_version;
///
/// assert_eq!(format_display_version("1.2.3", "production"), "v1.2.3");
/// assert_eq!(format_display_version("v1.2.3", "development"), "v1.2.3-dev");
/// ```
pub fn format_display_version(raw_version: &str, raw_environment: &str) -> String {
    let version = normalize_version(raw_version);
    let environment = normalize_environment(raw_environment);
    match environment.as_str() {
        "production" => format!("v{version}"),
        "development" => format!("v{version}-dev"),
        "staging" => format!("v{version}-staging"),
        other => format!("v{version}-{other}"),
    }
}
