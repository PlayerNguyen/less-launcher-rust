use sha1::Sha1;
use sha2::{Digest, Sha256};

use crate::HashAlgorithm;
use crate::hasher::hex;

/// Strategy/provider that streams bytes into one hash algorithm.
pub trait HashProvider {
    /// Algorithm implemented by this provider.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The [`HashAlgorithm`] computed by this provider.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let algorithm = provider.algorithm();
    /// ```
    fn algorithm(&self) -> HashAlgorithm;
    /// Feeds more bytes into the hash state.
    ///
    /// # Arguments
    ///
    /// * `bytes` - Byte slice to append to the hash input.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the internal hash state is updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// provider.update(b"hello");
    /// ```
    fn update(&mut self, bytes: &[u8]);
    /// Consumes the provider and returns the lowercase hex digest.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The final digest encoded as lowercase hexadecimal text.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let digest = provider.finish();
    /// ```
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
    /// Returns the algorithm this built-in provider was created for.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The stored [`HashAlgorithm`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let algorithm = provider.algorithm();
    /// ```
    fn algorithm(&self) -> HashAlgorithm {
        self.algorithm
    }

    /// Feeds bytes into the underlying SHA-1 or SHA-256 state.
    ///
    /// # Arguments
    ///
    /// * `bytes` - Byte slice to append to the hash input.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the digest state is updated in place.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// provider.update(b"hello");
    /// ```
    fn update(&mut self, bytes: &[u8]) {
        match &mut self.state {
            DigestState::Sha1(hasher) => hasher.update(bytes),
            DigestState::Sha256(hasher) => hasher.update(bytes),
        }
    }

    /// Finalizes the digest and returns its lowercase hex encoding.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The final hash as lowercase hexadecimal text.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let digest = provider.finish();
    /// ```
    fn finish(self: Box<Self>) -> String {
        match self.state {
            DigestState::Sha1(hasher) => hex(&hasher.finalize()),
            DigestState::Sha256(hasher) => hex(&hasher.finalize()),
        }
    }
}

/// Creates the built-in provider for `algorithm`.
///
/// # Arguments
///
/// * `algorithm` - Hash algorithm the provider should compute.
///
/// # Returns
///
/// A boxed [`HashProvider`] ready to accept input bytes.
///
/// # Examples
///
/// ```rust,ignore
/// let provider = provider_for(HashAlgorithm::Sha1);
/// ```
pub fn provider_for(algorithm: HashAlgorithm) -> Box<dyn HashProvider> {
    let state = match algorithm {
        HashAlgorithm::Sha1 => DigestState::Sha1(Sha1::new()),
        HashAlgorithm::Sha256 => DigestState::Sha256(Sha256::new()),
    };
    Box::new(BuiltinProvider { algorithm, state })
}
