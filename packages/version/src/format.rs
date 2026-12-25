// Pure helpers for normalizing build versions and environments.

/// Normalizes a version string by trimming whitespace and removing a leading `v`.
///
/// Empty values fall back to `0.0.0` so display strings are always valid.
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
