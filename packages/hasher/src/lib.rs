//! Hashing utilities with pluggable providers for every Less Launcher package.
//!
//! Callers select a [`HashAlgorithm`] (or provide a custom [`HashProvider`]) and stream bytes
//! through [`Hasher`], so checksum logic lives in one place instead of importing digest crates
//! directly.

mod algorithm;
mod hasher;
mod provider;

pub use algorithm::HashAlgorithm;
pub use hasher::{
    Hasher, digest, hash_file_with, matches_hex, sha1_bytes, sha256_bytes,
};
pub use provider::{HashProvider, provider_for};
