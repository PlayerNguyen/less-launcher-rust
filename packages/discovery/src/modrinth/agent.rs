//! Modrinth API User-Agent header construction.

use std::sync::LazyLock;

/// Descriptive User-Agent required by Modrinth's API.
static USER_AGENT: LazyLock<String> = LazyLock::new(|| {
    format!(
        "less-launcher/{} (https://github.com/PlayerNguyen/less-launcher-rust)",
        less_version::version()
    )
});

/// Returns the User-Agent header sent to Modrinth.
/// # Arguments
/// No arguments.
/// # Returns
/// A static string in `less-launcher/<version> (<repository>)` format.
/// # Examples
/// ```rust,ignore
/// let agent = user_agent();
/// ```
pub fn user_agent() -> &'static str {
    USER_AGENT.as_str()
}
