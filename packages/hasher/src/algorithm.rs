/// Hash algorithms supported by the launcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HashAlgorithm {
    Sha1,
    Sha256,
}

impl HashAlgorithm {
    /// Human-readable algorithm name used in error messages.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The lowercase static algorithm name (`"sha1"` or `"sha256"`).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use less_hasher::HashAlgorithm;
    ///
    /// let name = HashAlgorithm::Sha1.label();
    /// assert_eq!(name, "sha1");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            HashAlgorithm::Sha1 => "sha1",
            HashAlgorithm::Sha256 => "sha256",
        }
    }
}
