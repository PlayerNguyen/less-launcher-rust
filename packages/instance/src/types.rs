//! Data types shared by all loader-specific instance implementations.

use less_core::Loader;
use less_error::{Error, Result};

/// Identity and version metadata of a game instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstanceSpec {
    /// Stable instance id (used for the instance folder and UI keys).
    pub id: String,
    /// Display name shown by the launcher.
    pub name: String,
    /// Target Minecraft version (e.g. `1.21.4`).
    pub minecraft_version: String,
    /// Loader that provides this instance implementation.
    pub loader: Loader,
    /// Stable id of the provider that created this instance (e.g. `vanilla`).
    pub provider: String,
}

impl InstanceSpec {
    /// Creates a spec for any loader.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        minecraft_version: impl Into<String>,
        loader: Loader,
    ) -> Self {
        InstanceSpec {
            id: id.into(),
            name: name.into(),
            minecraft_version: minecraft_version.into(),
            loader,
            provider: loader.label().to_ascii_lowercase(),
        }
    }

    /// Creates a vanilla instance spec.
    pub fn vanilla(
        id: impl Into<String>,
        name: impl Into<String>,
        minecraft_version: impl Into<String>,
    ) -> Self {
        Self::new(id, name, minecraft_version, Loader::Vanilla)
    }

    /// Sets the stable provider id that created this spec.
    pub fn with_provider(mut self, provider: impl Into<String>) -> Self {
        self.provider = provider.into();
        self
    }

    /// Checks that id, name, Minecraft version and provider are non-empty.
    ///
    /// Returns [`Error::MissingField`] naming the first empty field.
    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() {
            return Err(Error::MissingField("instance id".to_string()));
        }
        if self.name.trim().is_empty() {
            return Err(Error::MissingField("instance name".to_string()));
        }
        if self.minecraft_version.trim().is_empty() {
            return Err(Error::MissingField("minecraft version".to_string()));
        }
        if self.provider.trim().is_empty() {
            return Err(Error::MissingField("instance provider".to_string()));
        }
        Ok(())
    }
}
