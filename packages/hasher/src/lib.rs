//! Hashing utilities with pluggable providers for every Less Launcher package.
//!
//! Callers select a [`HashAlgorithm`] (or provide a custom [`HashProvider`]) and stream bytes
//! through [`Hasher`], so checksum logic lives in one place instead of importing digest crates
//! directly.

use std::fs;
use std::io::Read;
use std::path::Path;

use less_error::Result;
use sha1::Sha1;
use sha2::{Digest, Sha256};

/// Hash algorithms supported by the launcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HashAlgorithm {
    Sha1,
    Sha256,
}

impl HashAlgorithm {
    /// Human-readable algorithm name used in error messages.
    pub const fn label(self) -> &'static str {
        match self {
            HashAlgorithm::Sha1 => "sha1",
            HashAlgorithm::Sha256 => "sha256",
        }
    }
}

/// Strategy/provider that streams bytes into one hash algorithm.
pub trait HashProvider {
    /// Algorithm implemented by this provider.
    fn algorithm(&self) -> HashAlgorithm;
    /// Feeds more bytes into the hash state.
    fn update(&mut self, bytes: &[u8]);
    /// Consumes the provider and returns the lowercase hex digest.
    fn finish(self: Box<Self>) -> String;
}

enum DigestState {
    Sha1(Sha1),
    Sha256(Sha256),
}

struct BuiltinProvider {
    algorithm: HashAlgorithm,
    state: DigestState,
}

impl HashProvider for BuiltinProvider {
    fn algorithm(&self) -> HashAlgorithm {
        self.algorithm
    }

    fn update(&mut self, bytes: &[u8]) {
        match &mut self.state {
            DigestState::Sha1(hasher) => hasher.update(bytes),
            DigestState::Sha256(hasher) => hasher.update(bytes),
        }
    }

    fn finish(self: Box<Self>) -> String {
        match self.state {
            DigestState::Sha1(hasher) => hex(&hasher.finalize()),
            DigestState::Sha256(hasher) => hex(&hasher.finalize()),
        }
    }
}

/// Creates the built-in provider for `algorithm`.
pub fn provider_for(algorithm: HashAlgorithm) -> Box<dyn HashProvider> {
    let state = match algorithm {
        HashAlgorithm::Sha1 => DigestState::Sha1(Sha1::new()),
        HashAlgorithm::Sha256 => DigestState::Sha256(Sha256::new()),
    };
    Box::new(BuiltinProvider { algorithm, state })
}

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

fn hex(bytes: &[u8]) -> String {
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
mod tests {
    use super::*;

    #[test]
    fn sha1_and_sha256_match_known_vectors() {
        assert_eq!(
            sha1_bytes(b"abc"),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn streaming_hasher_matches_digest_helper() {
        let mut hasher = Hasher::sha1();
        hasher.update(b"a");
        hasher.update(b"bc");
        assert_eq!(hasher.algorithm(), HashAlgorithm::Sha1);
        assert_eq!(hasher.finish(), sha1_bytes(b"abc"));
        assert!(matches_hex("ABC", "abc"));
    }
}
