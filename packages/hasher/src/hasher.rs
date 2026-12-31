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
    ///
    /// # Arguments
    ///
    /// * `algorithm` - Hash algorithm to use for digesting input bytes.
    ///
    /// # Returns
    ///
    /// A new streaming [`Hasher`] that has not consumed any bytes yet.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let hasher = Hasher::new(HashAlgorithm::Sha256);
    /// ```
    pub fn new(algorithm: HashAlgorithm) -> Self {
        Self::from_provider(provider_for(algorithm))
    }

    /// Creates a hasher from a custom provider implementation.
    ///
    /// # Arguments
    ///
    /// * `provider` - Boxed [`HashProvider`] supplying the hash state and operations.
    ///
    /// # Returns
    ///
    /// A new [`Hasher`] wrapping `provider`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let hasher = Hasher::from_provider(provider_for(HashAlgorithm::Sha1));
    /// ```
    pub fn from_provider(provider: Box<dyn HashProvider>) -> Self {
        Hasher { provider }
    }

    /// Hasher configured for SHA-1.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A new [`Hasher`] configured for SHA-1 hashing.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let hasher = Hasher::sha1();
    /// ```
    pub fn sha1() -> Self {
        Self::new(HashAlgorithm::Sha1)
    }

    /// Hasher configured for SHA-256.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A new [`Hasher`] configured for SHA-256 hashing.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let hasher = Hasher::sha256();
    /// ```
    pub fn sha256() -> Self {
        Self::new(HashAlgorithm::Sha256)
    }

    /// Algorithm implemented by this hasher.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The [`HashAlgorithm`] that this hasher computes.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// assert_eq!(Hasher::sha1().algorithm(), HashAlgorithm::Sha1);
    /// ```
    pub fn algorithm(&self) -> HashAlgorithm {
        self.provider.algorithm()
    }

    /// Feeds more bytes into the hash state.
    ///
    /// # Arguments
    ///
    /// * `bytes` - Slice of bytes to append to the ongoing hash state.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the hasher's internal state is updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let mut hasher = Hasher::sha256();
    /// hasher.update(b"hello");
    /// ```
    pub fn update(&mut self, bytes: &[u8]) {
        self.provider.update(bytes);
    }

    /// Finalizes the hash and returns the lowercase hex digest.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The lowercase hexadecimal digest string of all bytes fed so far.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let mut hasher = Hasher::sha256();
    /// hasher.update(b"hello");
    /// let digest = hasher.finish();
    /// ```
    pub fn finish(self) -> String {
        self.provider.finish()
    }
}

/// Encodes raw digest bytes as a lowercase hexadecimal string.
///
/// # Arguments
///
/// * `bytes` - Raw digest bytes to encode.
///
/// # Returns
///
/// A lowercase hexadecimal string with two characters per input byte.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(hex(&[0x0f, 0xff]), "0fff");
/// ```
pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Hex-encoded SHA-1 digest of `bytes`.
///
/// # Arguments
///
/// * `bytes` - Raw input bytes to hash.
///
/// # Returns
///
/// The lowercase hexadecimal SHA-1 digest of `bytes`.
///
/// # Examples
///
/// ```rust,ignore
/// let digest = sha1_bytes(b"hello");
/// ```
pub fn sha1_bytes(bytes: &[u8]) -> String {
    digest(HashAlgorithm::Sha1, bytes)
}

/// Hex-encoded SHA-256 digest of `bytes`.
///
/// # Arguments
///
/// * `bytes` - Raw input bytes to hash.
///
/// # Returns
///
/// The lowercase hexadecimal SHA-256 digest of `bytes`.
///
/// # Examples
///
/// ```rust,ignore
/// let digest = sha256_bytes(b"hello");
/// ```
pub fn sha256_bytes(bytes: &[u8]) -> String {
    digest(HashAlgorithm::Sha256, bytes)
}

/// Computes the hex digest of `bytes` with `algorithm`.
///
/// # Arguments
///
/// * `algorithm` - Hash algorithm to apply to `bytes`.
/// * `bytes` - Raw input bytes to hash.
///
/// # Returns
///
/// The lowercase hexadecimal digest of `bytes` using `algorithm`.
///
/// # Examples
///
/// ```rust,ignore
/// let digest = digest(HashAlgorithm::Sha1, b"hello");
/// ```
pub fn digest(algorithm: HashAlgorithm, bytes: &[u8]) -> String {
    let mut hasher = Hasher::new(algorithm);
    hasher.update(bytes);
    hasher.finish()
}

/// Hashes a file in chunks, calling `on_chunk` after each chunk (for progress/cancellation).
///
/// # Arguments
///
/// * `path` - Path to the file to hash.
/// * `algorithm` - Hash algorithm to use.
/// * `on_chunk` - Callback invoked before each chunk read; returning an error aborts hashing.
///
/// # Returns
///
/// The lowercase hexadecimal digest of the file, or an error if opening, reading, or the
/// callback fails.
///
/// # Examples
///
/// ```rust,ignore
/// let digest = hash_file_with(path, HashAlgorithm::Sha1, || Ok(()))?;
/// ```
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
///
/// # Arguments
///
/// * `actual` - Computed hexadecimal digest.
/// * `expected` - Expected hexadecimal digest; surrounding whitespace is ignored.
///
/// # Returns
///
/// `true` if the two digests match ignoring ASCII case, otherwise `false`.
///
/// # Examples
///
/// ```rust,ignore
/// assert!(matches_hex("ABCDEF", "abcdef"));
/// ```
pub fn matches_hex(actual: &str, expected: &str) -> bool {
    actual.eq_ignore_ascii_case(expected.trim())
}

#[cfg(test)]
#[path = "test_hasher.rs"]
mod tests;
