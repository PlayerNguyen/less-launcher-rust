//! Error types returned by the resolver and HTTP client.

use std::fmt;

/// Errors returned by `less-minecraft`.
#[derive(Debug)]
pub enum Error {
    /// Filesystem I/O failure.
    Io(std::io::Error),
    /// JSON parsing or serialization failure.
    Json(serde_json::Error),
    /// HTTP/network failure or timeout.
    Http(String),
    /// Requested version id is not present in the manifest.
    VersionNotFound(String),
    /// `inheritsFrom` chain loops back to an already visited version.
    InheritanceCycle(String),
    /// Library name is not a valid Maven coordinate.
    InvalidCoordinate(String),
    /// A required launch field (e.g. `mainClass`) is missing or empty.
    MissingField(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(err) => write!(f, "i/o error: {err}"),
            Error::Json(err) => write!(f, "invalid Minecraft JSON: {err}"),
            Error::Http(message) => write!(f, "http error: {message}"),
            Error::VersionNotFound(id) => write!(f, "version not found: {id}"),
            Error::InheritanceCycle(id) => write!(f, "cyclic inheritance at version: {id}"),
            Error::InvalidCoordinate(value) => write!(f, "invalid maven coordinate: {value}"),
            Error::MissingField(field) => write!(f, "missing required field: {field}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Error::Io(value)
    }
}

impl From<serde_json::Error> for Error {
    fn from(value: serde_json::Error) -> Self {
        Error::Json(value)
    }
}

/// Convenience alias for results returned by this crate.
pub type Result<T> = std::result::Result<T, Error>;
