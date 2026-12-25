//! Streaming HTTP downloads with SHA-1/SHA-256 verification, cancellation and progress.
//!
//! Partial downloads always live under `<root>/cache/tmp` and are renamed into place only after
//! size/hash verification. Existing cached files are verified as cache hits: they count toward
//! completed bytes but never toward measured network speed.

mod checksum;
mod stream;
mod task;
mod url;

pub use task::{download_task, sha1_file};
pub use url::download_url_verified;
