use std::fmt;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Json(serde_json::Error),
    Http(String),
    VersionNotFound(String),
    InheritanceCycle(String),
    InvalidCoordinate(String),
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

pub type Result<T> = std::result::Result<T, Error>;
