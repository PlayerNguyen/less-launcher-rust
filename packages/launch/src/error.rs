//! Error helpers shared by the launch worker modules.

use less_error::{Error, Result};

/// Error message used when a launch was cancelled by the user.
pub const CANCELLED_MESSAGE: &str = "launch cancelled";

/// Returns an error when `cancelled()` is true.
pub fn check_cancelled(cancelled: impl FnOnce() -> bool) -> Result<()> {
    if cancelled() {
        Err(Error::Other(CANCELLED_MESSAGE.to_string()))
    } else {
        Ok(())
    }
}

/// Returns `true` when `err` is a cancellation error.
pub fn is_cancelled(err: &Error) -> bool {
    matches!(err, Error::Other(message) if message == CANCELLED_MESSAGE)
}

/// Wraps an error with a user-facing context prefix.
pub fn context(context: impl AsRef<str>, err: Error) -> Error {
    Error::Other(format!("{}: {err}", context.as_ref()))
}

/// Formats an underlying I/O error with a path for clear UI messages.
pub fn io_context(context: impl AsRef<str>, path: &std::path::Path, err: &std::io::Error) -> Error {
    Error::Other(format!(
        "{} {}: {err}",
        context.as_ref(),
        path.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cancellation_errors() {
        let err = check_cancelled(|| true).unwrap_err();
        assert!(is_cancelled(&err));
        assert!(!is_cancelled(&Error::Other("other".into())));
        assert!(check_cancelled(|| false).is_ok());
    }
}
