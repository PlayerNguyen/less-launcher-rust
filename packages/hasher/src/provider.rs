use sha1::Sha1;
use sha2::{Digest, Sha256};

use crate::HashAlgorithm;
use crate::hasher::hex;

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
