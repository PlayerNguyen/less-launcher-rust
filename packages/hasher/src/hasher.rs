use std::fs;
use std::io::Read;
use std::path::Path;

use less_error::Result;

use crate::{HashAlgorithm, HashProvider, provider_for};

/// Streaming hasher backed by a [`HashProvider`].
pub struct Hasher {
    provider: Box<dyn HashProvider>,
}

impl Hasher {
    /// Creates a hasher for `algorithm` using the built-in provider.
    pub fn new(algorithm: HashAlgorithm) -> Self {
        Self::from_provider(provider_for(algorithm))
    }

    /// Creates a hasher from a custom provider implementation.
    pub fn from_provider(provider: Box<dyn HashProvider>) -> Self {
        Hasher { provider }
    }

    /// Hasher configured for SHA-1.
    pub fn sha1() -> Self {
        Self::new(HashAlgorithm::Sha1)
    }

    /// Hasher configured for SHA-256.
    pub fn sha256() -> Self {
        Self::new(HashAlgorithm::Sha256)
    }

    /// Algorithm implemented by this hasher.
    pub fn algorithm(&self) -> HashAlgorithm {
        self.provider.algorithm()
    }

    /// Feeds more bytes into the hash state.
    pub fn update(&mut self, bytes: &[u8]) {
        self.provider.update(bytes);
    }

    /// Finalizes the hash and returns the lowercase hex digest.
    pub fn finish(self) -> String {
        self.provider.finish()
    }
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Hex-encoded SHA-1 digest of `bytes`.
pub fn sha1_bytes(bytes: &[u8]) -> String {
    digest(HashAlgorithm::Sha1, bytes)
}

/// Hex-encoded SHA-256 digest of `bytes`.
pub fn sha256_bytes(bytes: &[u8]) -> String {
    digest(HashAlgorithm::Sha256, bytes)
}

/// Computes the hex digest of `bytes` with `algorithm`.
pub fn digest(algorithm: HashAlgorithm, bytes: &[u8]) -> String {
    let mut hasher = Hasher::new(algorithm);
    hasher.update(bytes);
    hasher.finish()
}

/// Hashes a file in chunks, calling `on_chunk` after each chunk (for progress/cancellation).
pub fn hash_file_with<F>(
    path: &Path,
    algorithm: HashAlgorithm,
    mut on_chunk: F,
) -> Result<String>
where
    F: FnMut() -> Result<()>,
{
    let mut file = fs::File::open(path)?;
    let mut hasher = Hasher::new(algorithm);
    let mut buffer = [0u8; 64 * 1024];
    loop {
        on_chunk()?;
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finish())
}

/// Case-insensitive comparison between an actual and expected hex digest.
pub fn matches_hex(actual: &str, expected: &str) -> bool {
    actual.eq_ignore_ascii_case(expected.trim())
}

#[cfg(test)]
#[path = "test_hasher.rs"]
mod tests;
