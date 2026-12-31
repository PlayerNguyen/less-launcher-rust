//! Error helpers shared by the launch worker modules.

use less_error::{Error, Result};

/// Error message used when a launch was cancelled by the user.
pub const CANCELLED_MESSAGE: &str = "launch cancelled";

/// Returns an error when `cancelled()` is true.
///
/// # Arguments
///
/// * `cancelled` - Closure returning whether the launch has been cancelled.
///
/// # Returns
///
/// `Ok(())` when not cancelled, otherwise an [`Error::Other`] carrying [`CANCELLED_MESSAGE`].
///
/// # Examples
///
/// ```rust,ignore
/// check_cancelled(|| cancel.load(Ordering::SeqCst))?;
/// ```
pub fn check_cancelled(cancelled: impl FnOnce() -> bool) -> Result<()> {
    if cancelled() {
        Err(Error::Other(CANCELLED_MESSAGE.to_string()))
    } else {
        Ok(())
    }
}

/// Returns `true` when `err` is a cancellation error.
///
/// # Arguments
///
/// * `err` - Error value to inspect.
///
/// # Returns
///
/// `true` when `err` is an [`Error::Other`] with the cancellation message, otherwise `false`.
///
/// # Examples
///
/// ```rust,ignore
/// if is_cancelled(&err) {
///     // Treat as user cancellation.
/// }
/// ```
pub fn is_cancelled(err: &Error) -> bool {
    matches!(err, Error::Other(message) if message == CANCELLED_MESSAGE)
}

/// Wraps an error with a user-facing context prefix.
///
/// # Arguments
///
/// * `context` - Prefix describing the operation that failed.
/// * `err` - Underlying error to include after the prefix.
///
/// # Returns
///
/// An [`Error::Other`] formatted as `<context>: <err>`.
///
/// # Examples
///
/// ```rust,ignore
/// let err = context("cannot parse version metadata", source_err);
/// ```
pub fn context(context: impl AsRef<str>, err: Error) -> Error {
    Error::Other(format!("{}: {err}", context.as_ref()))
}

/// Formats an underlying I/O error with a path for clear UI messages.
///
/// # Arguments
///
/// * `context` - Prefix describing the operation that failed.
/// * `path` - Filesystem path involved in the failure.
/// * `err` - Underlying I/O error to include.
///
/// # Returns
///
/// An [`Error::Other`] formatted as `<context> <path>: <err>`.
///
/// # Examples
///
/// ```rust,ignore
/// io_context("cannot create directory", parent, &err)
/// ```
pub fn io_context(context: impl AsRef<str>, path: &std::path::Path, err: &std::io::Error) -> Error {
    Error::Other(format!(
        "{} {}: {err}",
        context.as_ref(),
        path.display()
    ))
}

#[cfg(test)]
#[path = "test_error.rs"]
mod tests;
