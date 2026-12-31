#![warn(missing_docs)]

//! Shared error types for Less Launcher packages.
//!
//! Provides a small, dependency-light [`Error`] enum covering common failure classes
//! (I/O, JSON, HTTP, missing data, invalid input, missing fields) plus a crate-wide
//! [`Result`] alias.

use std::fmt;

/// Shared error type used across Less Launcher packages.
#[derive(Debug)]
pub enum Error {
    /// Filesystem I/O failure.
    Io(std::io::Error),
    /// JSON parsing or serialization failure.
    Json(serde_json::Error),
    /// HTTP/network failure or timeout.
    Http(String),
    /// A requested resource or identifier could not be found.
    NotFound(String),
    /// Input data is malformed or violates a domain invariant.
    InvalidInput(String),
    /// A required field is missing or empty.
    MissingField(String),
    /// A feature or loader is recognised but not implemented yet.
    Unsupported(String),
    /// Any other error not covered by a dedicated variant.
    Other(String),
}

impl fmt::Display for Error {
    /// Formats the error as a human-readable message.
    ///
    /// # Arguments
    ///
    /// * `f` - Formatter supplied by `std::fmt` to write the display output into.
    ///
    /// # Returns
    ///
    /// The formatting result, or a formatting error if writing fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let error = Error::NotFound("version".into());
    /// assert_eq!(error.to_string(), "not found: version");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(err) => write!(f, "i/o error: {err}"),
            Error::Json(err) => write!(f, "invalid JSON: {err}"),
            Error::Http(message) => write!(f, "http error: {message}"),
            Error::NotFound(message) => write!(f, "not found: {message}"),
            Error::InvalidInput(message) => write!(f, "invalid input: {message}"),
            Error::MissingField(field) => write!(f, "missing required field: {field}"),
            Error::Unsupported(message) => write!(f, "unsupported: {message}"),
            Error::Other(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    /// Converts an I/O error into the shared [`Error::Io`] variant.
    ///
    /// # Arguments
    ///
    /// * `value` - The underlying `std::io::Error` to wrap.
    ///
    /// # Returns
    ///
    /// A new [`Error::Io`] containing `value`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let error: Error = std::io::Error::other("boom").into();
    /// ```
    fn from(value: std::io::Error) -> Self {
        Error::Io(value)
    }
}

impl From<serde_json::Error> for Error {
    /// Converts a JSON error into the shared [`Error::Json`] variant.
    ///
    /// # Arguments
    ///
    /// * `value` - The `serde_json::Error` to wrap.
    ///
    /// # Returns
    ///
    /// A new [`Error::Json`] containing `value`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let error: Error = serde_json::from_str::<i32>("{").unwrap_err().into();
    /// ```
    fn from(value: serde_json::Error) -> Self {
        Error::Json(value)
    }
}

impl From<String> for Error {
    /// Converts an owned message into the shared [`Error::Other`] variant.
    ///
    /// # Arguments
    ///
    /// * `value` - Owned message describing the failure.
    ///
    /// # Returns
    ///
    /// A new [`Error::Other`] carrying `value`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let error: Error = String::from("custom failure").into();
    /// ```
    fn from(value: String) -> Self {
        Error::Other(value)
    }
}

impl From<&str> for Error {
    /// Converts a string slice into the shared [`Error::Other`] variant.
    ///
    /// # Arguments
    ///
    /// * `value` - Borrowed message describing the failure.
    ///
    /// # Returns
    ///
    /// A new [`Error::Other`] owning a copy of `value`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let error: Error = "custom".into();
    /// ```
    fn from(value: &str) -> Self {
        Error::Other(value.to_string())
    }
}

/// Convenience alias for results returned by Less Launcher packages.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_io_json_and_string_errors() {
        let io: Error = std::io::Error::other("boom").into();
        assert!(matches!(io, Error::Io(_)));
        assert!(io.to_string().contains("boom"));

        let json: Error = serde_json::from_str::<i32>("{").unwrap_err().into();
        assert!(matches!(json, Error::Json(_)));

        let other: Error = "custom".into();
        assert_eq!(other.to_string(), "custom");
        assert_eq!(Error::NotFound("version".into()).to_string(), "not found: version");
        assert_eq!(
            Error::Unsupported("fabric".into()).to_string(),
            "unsupported: fabric"
        );
    }
}
